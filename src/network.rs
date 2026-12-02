use std::collections::{HashMap, HashSet, VecDeque};

/// 3D block coordinate in a Horizon world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl BlockPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// Returns the 6 orthogonal neighbor positions.
    pub fn neighbors(self) -> [BlockPos; 6] {
        [
            BlockPos::new(self.x + 1, self.y, self.z),
            BlockPos::new(self.x - 1, self.y, self.z),
            BlockPos::new(self.x, self.y + 1, self.z),
            BlockPos::new(self.x, self.y - 1, self.z),
            BlockPos::new(self.x, self.y, self.z + 1),
            BlockPos::new(self.x, self.y, self.z - 1),
        ]
    }
}

/// Priority levels for connected inventories (matches Tom's Storage `Priority`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Priority {
    Lowest = -2,
    Low = -1,
    #[default]
    Normal = 0,
    High = 1,
    Highest = 2,
}

/// Aggregated item stack across a storage network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredItemStack {
    pub item_id: String,
    pub count: u64,
    pub nbt_hash: Option<u64>,
}

impl StoredItemStack {
    pub fn new(item_id: impl Into<String>, count: u64) -> Self {
        Self {
            item_id: item_id.into(),
            count,
            nbt_hash: None,
        }
    }
}

/// Abstract inventory node in the storage network.
pub trait InventoryNode {
    fn pos(&self) -> BlockPos;
    fn priority(&self) -> Priority {
        Priority::Normal
    }
    fn list_stacks(&self) -> Vec<StoredItemStack>;
    fn insert(&mut self, stack: StoredItemStack) -> u64;
    fn extract(&mut self, item_id: &str, max_amount: u64) -> u64;
}

/// Graph-based storage network discovered via BFS from an Inventory Connector.
#[derive(Default)]
pub struct StorageNetwork {
    pub cables: HashSet<BlockPos>,
    pub inventories: Vec<BlockPos>,
}

impl StorageNetwork {
    /// Discovers all connected cables and inventory positions starting from `origin`.
    pub fn discover<F>(origin: BlockPos, is_cable_or_trim: F, is_inventory: impl Fn(BlockPos) -> bool) -> Self
    where
        F: Fn(BlockPos) -> bool,
    {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        let mut network = Self::default();

        visited.insert(origin);
        queue.push_back(origin);

        while let Some(pos) = queue.pop_front() {
            for next in pos.neighbors() {
                if !visited.insert(next) {
                    continue;
                }
                if is_cable_or_trim(next) {
                    network.cables.insert(next);
                    queue.push_back(next);
                } else if is_inventory(next) {
                    network.inventories.push(next);
                }
            }
        }
        network
    }

    /// Aggregates all item stacks across connected inventories.
    pub fn aggregate_stacks<N: InventoryNode>(nodes: &[N]) -> Vec<StoredItemStack> {
        let mut totals: HashMap<String, u64> = HashMap::new();
        for node in nodes {
            for stack in node.list_stacks() {
                *totals.entry(stack.item_id).or_insert(0) += stack.count;
            }
        }
        totals
            .into_iter()
            .map(|(item_id, count)| StoredItemStack::new(item_id, count))
            .collect()
    }

    /// Inserts an item stack into the highest-priority available inventories.
    pub fn insert_into<N: InventoryNode>(nodes: &mut [N], mut stack: StoredItemStack) -> u64 {
        let mut indices: Vec<usize> = (0..nodes.len()).collect();
        indices.sort_by(|&a, &b| nodes[b].priority().cmp(&nodes[a].priority()));

        let mut remaining = stack.count;
        for idx in indices {
            if remaining == 0 {
                break;
            }
            stack.count = remaining;
            remaining = nodes[idx].insert(stack.clone());
        }
        remaining
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockInventory {
        pos: BlockPos,
        priority: Priority,
        stacks: Vec<StoredItemStack>,
        capacity: u64,
    }

    impl InventoryNode for MockInventory {
        fn pos(&self) -> BlockPos {
            self.pos
        }

        fn priority(&self) -> Priority {
            self.priority
        }

        fn list_stacks(&self) -> Vec<StoredItemStack> {
            self.stacks.clone()
        }

        fn insert(&mut self, stack: StoredItemStack) -> u64 {
            let current: u64 = self.stacks.iter().map(|s| s.count).sum();
            let space = self.capacity.saturating_sub(current);
            let to_insert = stack.count.min(space);
            if to_insert > 0 {
                if let Some(existing) = self.stacks.iter_mut().find(|s| s.item_id == stack.item_id) {
                    existing.count += to_insert;
                } else {
                    self.stacks.push(StoredItemStack::new(stack.item_id, to_insert));
                }
            }
            stack.count - to_insert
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
    fn bfs_discovers_connected_cables_and_inventories() {
        let origin = BlockPos::new(0, 0, 0);
        let cable1 = BlockPos::new(1, 0, 0);
        let chest1 = BlockPos::new(2, 0, 0);

        let net = StorageNetwork::discover(
            origin,
            |p| p == cable1,
            |p| p == chest1,
        );

        assert!(net.cables.contains(&cable1));
        assert_eq!(net.inventories, vec![chest1]);
    }

    #[test]
    fn priority_insertion_fills_highest_priority_first() {
        let mut nodes = vec![
            MockInventory {
                pos: BlockPos::new(0, 0, 0),
                priority: Priority::Low,
                stacks: vec![],
                capacity: 64,
            },
            MockInventory {
                pos: BlockPos::new(1, 0, 0),
                priority: Priority::High,
                stacks: vec![],
                capacity: 32,
            },
        ];

        let leftover = StorageNetwork::insert_into(&mut nodes, StoredItemStack::new("minecraft:iron_ingot", 40));
        assert_eq!(leftover, 0);
        assert_eq!(nodes[1].stacks[0].count, 32); // High priority filled first
        assert_eq!(nodes[0].stacks[0].count, 8);  // Remainder went to Low priority
    }
}
