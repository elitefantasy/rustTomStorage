use crate::network::StoredItemStack;

/// Sorting modes supported by Tom's Storage terminals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortingType {
    #[default]
    Amount,
    Name,
    Mod,
    Id,
    SpaceEfficiency,
}

/// State for a Storage Terminal or Crafting Terminal UI.
#[derive(Debug, Default)]
pub struct StorageTerminalState {
    pub search_query: String,
    pub sorting: SortingType,
    pub reverse_sort: bool,
    pub crafting_grid: [Option<StoredItemStack>; 9],
}

impl StorageTerminalState {
    /// Filters and sorts `stacks` according to the terminal's current search and sort settings.
    pub fn filter_and_sort(&self, mut stacks: Vec<StoredItemStack>) -> Vec<StoredItemStack> {
        let query = self.search_query.trim().to_lowercase();
        if !query.is_empty() {
            stacks.retain(|s| s.item_id.to_lowercase().contains(&query));
        }

        stacks.sort_by(|a, b| {
            let ord = match self.sorting {
                SortingType::Amount => b.count.cmp(&a.count),
                SortingType::Name | SortingType::Id => a.item_id.cmp(&b.item_id),
                SortingType::Mod => {
                    let mod_a = a.item_id.split(':').next().unwrap_or("");
                    let mod_b = b.item_id.split(':').next().unwrap_or("");
                    mod_a.cmp(mod_b).then_with(|| a.item_id.cmp(&b.item_id))
                }
                SortingType::SpaceEfficiency => b.count.cmp(&a.count),
            };
            if self.reverse_sort { ord.reverse() } else { ord }
        });

        stacks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_and_sort_by_amount() {
        let state = StorageTerminalState {
            search_query: "iron".to_string(),
            sorting: SortingType::Amount,
            reverse_sort: false,
            crafting_grid: Default::default(),
        };

        let stacks = vec![
            StoredItemStack::new("minecraft:iron_nugget", 10),
            StoredItemStack::new("minecraft:diamond", 64),
            StoredItemStack::new("minecraft:iron_ingot", 32),
        ];

        let result = state.filter_and_sort(stacks);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].item_id, "minecraft:iron_ingot");
        assert_eq!(result[1].item_id, "minecraft:iron_nugget");
    }
}
