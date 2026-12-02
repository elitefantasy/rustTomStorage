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
