use std::collections::HashSet;

/// Item filtering modes matching Tom's Storage filter items.
#[derive(Debug, Clone)]
pub enum ItemFilter {
    /// Matches exact item IDs (whitelist or blacklist).
    Simple {
        items: HashSet<String>,
        allow_list: bool,
    },
    /// Matches item tags (e.g. `minecraft:logs`).
    Tag {
        tags: HashSet<String>,
        allow_list: bool,
    },
    /// Matches any item already present in the target inventory.
    Polymorphic {
        present_items: HashSet<String>,
    },
}

impl ItemFilter {
    /// Returns `true` if `item_id` (with its `item_tags`) passes this filter.
    pub fn matches(&self, item_id: &str, item_tags: &[&str]) -> bool {
        match self {
            ItemFilter::Simple { items, allow_list } => {
                let contained = items.contains(item_id);
                if *allow_list { contained } else { !contained }
            }
            ItemFilter::Tag { tags, allow_list } => {
                let has_tag = item_tags.iter().any(|t| tags.contains(*t));
                if *allow_list { has_tag } else { !has_tag }
            }
            ItemFilter::Polymorphic { present_items } => present_items.contains(item_id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_allow_and_block_lists() {
        let mut items = HashSet::new();
        items.insert("minecraft:diamond".to_string());

        let allow = ItemFilter::Simple { items: items.clone(), allow_list: true };
        assert!(allow.matches("minecraft:diamond", &[]));
        assert!(!allow.matches("minecraft:dirt", &[]));

        let block = ItemFilter::Simple { items, allow_list: false };
        assert!(!block.matches("minecraft:diamond", &[]));
        assert!(block.matches("minecraft:dirt", &[]));
    }

    #[test]
    fn tag_filter_matches_tags() {
        let mut tags = HashSet::new();
        tags.insert("minecraft:logs".to_string());

        let filter = ItemFilter::Tag { tags, allow_list: true };
        assert!(filter.matches("minecraft:oak_log", &["minecraft:logs"]));
        assert!(!filter.matches("minecraft:stone", &["minecraft:stone_bricks"]));
    }
}
