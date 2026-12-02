use crate::filter::ItemFilter;
use crate::network::{InventoryNode, StoredItemStack};

/// Filtered inventory hopper that moves items between two `InventoryNode`s.
#[derive(Debug)]
pub struct BasicInventoryHopper {
    pub enabled: bool,
    pub cooldown_ticks: u32,
    pub transfer_rate: u64,
    pub filter: Option<ItemFilter>,
}

impl Default for BasicInventoryHopper {
    fn default() -> Self {
        Self {
            enabled: true,
            cooldown_ticks: 0,
            transfer_rate: 1,
            filter: None,
        }
    }
}

impl BasicInventoryHopper {
    /// Advances one game tick and attempts to transfer items from `source` to `dest`.
    /// Returns the number of items transferred.
    pub fn tick_transfer<S: InventoryNode, D: InventoryNode>(
        &mut self,
        source: &mut S,
        dest: &mut D,
    ) -> u64 {
        if !self.enabled {
            return 0;
        }
        if self.cooldown_ticks > 0 {
            self.cooldown_ticks -= 1;
            return 0;
        }

        let candidate = source.list_stacks().into_iter().find(|stack| {
            stack.count > 0
                && match &self.filter {
                    Some(f) => f.matches(&stack.item_id, &[]),
                    None => true,
                }
        });

        let Some(stack) = candidate else {
            return 0;
        };

        let want = stack.count.min(self.transfer_rate);
        let extracted = source.extract(&stack.item_id, want);
        if extracted == 0 {
            return 0;
        }

        let leftover = dest.insert(StoredItemStack::new(stack.item_id.clone(), extracted));
        if leftover > 0 {
            source.insert(StoredItemStack::new(stack.item_id, leftover));
        }

        let moved = extracted - leftover;
        if moved > 0 {
            self.cooldown_ticks = 8;
        }
        moved
    }
}

/// Emits a redstone signal based on the count of a target item in the storage network.
#[derive(Debug, Default)]
pub struct LevelEmitter {
    pub target_item: Option<String>,
    pub threshold: u64,
    pub emit_when_greater_or_equal: bool,
}

impl LevelEmitter {
    /// Returns `true` if the emitter should output a redstone signal.
    pub fn should_emit(&self, stacks: &[StoredItemStack]) -> bool {
        let Some(target) = &self.target_item else {
            return false;
        };
        let total: u64 = stacks
            .iter()
            .filter(|s| &s.item_id == target)
            .map(|s| s.count)
            .sum();

        if self.emit_when_greater_or_equal {
            total >= self.threshold
        } else {
            total < self.threshold
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::BlockPos;
    use std::collections::HashSet;

    struct SimpleNode {
        pos: BlockPos,
        stacks: Vec<StoredItemStack>,
    }

    impl InventoryNode for SimpleNode {
        fn pos(&self) -> BlockPos {
            self.pos
        }

        fn list_stacks(&self) -> Vec<StoredItemStack> {
            self.stacks.clone()
        }

        fn insert(&mut self, stack: StoredItemStack) -> u64 {
            if let Some(existing) = self.stacks.iter_mut().find(|s| s.item_id == stack.item_id) {
                existing.count += stack.count;
            } else {
                self.stacks.push(stack);
            }
            0
        }

        fn extract(&mut self, item_id: &str, max_amount: u64) -> u64 {
            if let Some(existing) = self.stacks.iter_mut().find(|s| s.item_id == item_id) {
                let taken = existing.count.min(max_amount);
                existing.count -= taken;
                taken
            } else {
                0
            }
        }
    }

    #[test]
    fn hopper_transfers_only_filtered_items() {
        let mut allowed = HashSet::new();
        allowed.insert("minecraft:iron_ingot".to_string());

        let mut hopper = BasicInventoryHopper {
            filter: Some(ItemFilter::Simple {
                items: allowed,
                allow_list: true,
            }),
            ..Default::default()
        };

        let mut src = SimpleNode {
            pos: BlockPos::new(0, 0, 0),
            stacks: vec![
                StoredItemStack::new("minecraft:dirt", 10),
                StoredItemStack::new("minecraft:iron_ingot", 5),
            ],
        };
        let mut dst = SimpleNode {
            pos: BlockPos::new(1, 0, 0),
            stacks: vec![],
        };

        let moved = hopper.tick_transfer(&mut src, &mut dst);
        assert_eq!(moved, 1);
        assert_eq!(dst.stacks.len(), 1);
        assert_eq!(dst.stacks[0].item_id, "minecraft:iron_ingot");
        assert_eq!(dst.stacks[0].count, 1);
    }

    #[test]
    fn level_emitter_checks_threshold() {
        let emitter = LevelEmitter {
            target_item: Some("minecraft:diamond".to_string()),
            threshold: 10,
            emit_when_greater_or_equal: true,
        };

        assert!(!emitter.should_emit(&[StoredItemStack::new("minecraft:diamond", 9)]));
        assert!(emitter.should_emit(&[StoredItemStack::new("minecraft:diamond", 10)]));
    }
}
