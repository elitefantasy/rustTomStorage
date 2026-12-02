use crate::network::StoredItemStack;
use crate::terminal::StorageTerminalState;
use horizon_mod_sdk::ui::{Draw, Point, Rect};

/// Builds the Horizon UI draw list for a Storage Terminal or Crafting Terminal screen.
pub fn build_terminal_draws(
    state: &StorageTerminalState,
    stacks: Vec<StoredItemStack>,
    origin_x: f32,
    origin_y: f32,
) -> Vec<Draw> {
    let mut draws = Vec::new();

    // Panel background
    draws.push(Draw::Fill((
        Rect {
            x: origin_x,
            y: origin_y,
            w: 194.0,
            h: 202.0,
        },
        0xE0_22_22_28,
    )));

    // Search bar
    draws.push(Draw::Fill((
        Rect {
            x: origin_x + 8.0,
            y: origin_y + 8.0,
            w: 150.0,
            h: 14.0,
        },
        0xFF_12_12_16,
    )));
    draws.push(Draw::Text((
        if state.search_query.is_empty() {
            "Search...".to_string()
        } else {
            state.search_query.clone()
        },
        Point {
            x: origin_x + 12.0,
            y: origin_y + 11.0,
        },
        0xFF_EE_EE_EE,
        false,
    )));

    // Filtered & sorted 9x5 item grid
    let visible = state.filter_and_sort(stacks);
    for (idx, stack) in visible.iter().take(45).enumerate() {
        let col = (idx % 9) as f32;
        let row = (idx / 9) as f32;
        let slot_x = origin_x + 8.0 + col * 18.0;
        let slot_y = origin_y + 28.0 + row * 18.0;

        draws.push(Draw::Fill((
            Rect {
                x: slot_x,
                y: slot_y,
                w: 16.0,
                h: 16.0,
            },
            0xFF_38_38_42,
        )));
        draws.push(Draw::Item((
            stack.item_id.clone(),
            String::new(),
            Point {
                x: slot_x,
                y: slot_y,
            },
            1.0,
        )));
    }

    draws
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_panel_and_item_draws() {
        let state = StorageTerminalState::default();
        let stacks = vec![
            StoredItemStack::new("minecraft:diamond", 12),
            StoredItemStack::new("minecraft:iron_ingot", 64),
        ];
        let draws = build_terminal_draws(&state, stacks, 100.0, 50.0);
        // Panel + search bar + search text + 2*(slot bg + item) = 7 draws
        assert_eq!(draws.len(), 7);
    }
}
