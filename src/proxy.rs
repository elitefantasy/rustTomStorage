use crate::filter::ItemFilter;
use crate::network::{BlockPos, InventoryNode, Priority, StoredItemStack};

/// Proxies another `InventoryNode` at `proxy_pos`, optionally applying a filter and priority.
pub struct InventoryProxy<'a, N: InventoryNode> {
    pub proxy_pos: BlockPos,
    pub target: &'a mut N,
    pub filter: Option<ItemFilter>,
    pub priority: Priority,
}

impl<'a, N: InventoryNode> InventoryNode for InventoryProxy<'a, N> {
    fn pos(&self) -> BlockPos {
        self.proxy_pos
    }

    fn priority(&self) -> Priority {
        self.priority
    }

    fn list_stacks(&self) -> Vec<StoredItemStack> {
        let stacks = self.target.list_stacks();
        match &self.filter {
            Some(f) => stacks
                .into_iter()
                .filter(|s| f.matches(&s.item_id, &[]))
                .collect(),
            None => stacks,
        }
    }

    fn insert(&mut self, stack: StoredItemStack) -> u64 {
        if let Some(f) = &self.filter {
            if !f.matches(&stack.item_id, &[]) {
                return stack.count;
            }
        }
        self.target.insert(stack)
    }

    fn extract(&mut self, item_id: &str, max_amount: u64) -> u64 {
        if let Some(f) = &self.filter {
            if !f.matches(item_id, &[]) {
                return 0;
            }
        }
        self.target.extract(item_id, max_amount)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    struct MockTarget {
        pos: BlockPos,
        stacks: Vec<StoredItemStack>,
    }

    impl InventoryNode for MockTarget {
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
    fn proxy_enforces_filter_on_insert_and_list() {
        let mut allowed = HashSet::new();
        allowed.insert("minecraft:gold_ingot".to_string());

        let mut target = MockTarget {
            pos: BlockPos::new(0, 0, 0),
            stacks: vec![
                StoredItemStack::new("minecraft:dirt", 5),
                StoredItemStack::new("minecraft:gold_ingot", 3),
            ],
        };

        let mut proxy = InventoryProxy {
            proxy_pos: BlockPos::new(1, 0, 0),
            target: &mut target,
            filter: Some(ItemFilter::Simple {
                items: allowed,
                allow_list: true,
            }),
            priority: Priority::High,
        };

        assert_eq!(proxy.list_stacks().len(), 1);
        assert_eq!(proxy.list_stacks()[0].item_id, "minecraft:gold_ingot");

        // Blocked item is rejected (all 4 returned as leftover)
        assert_eq!(proxy.insert(StoredItemStack::new("minecraft:dirt", 4)), 4);
        // Allowed item is inserted
        assert_eq!(proxy.insert(StoredItemStack::new("minecraft:gold_ingot", 2)), 0);
        assert_eq!(proxy.list_stacks()[0].count, 5);
    }
}
