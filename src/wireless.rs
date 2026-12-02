use crate::network::BlockPos;

/// Wireless terminal access range and dimension rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WirelessTerminalKind {
    /// Standard wireless terminal: limited range (default 16 blocks), same dimension only.
    Standard { range: u32 },
    /// Advanced wireless terminal: extended range (default 64 blocks), optional cross-dimension.
    Advanced { range: u32, cross_dimension: bool },
}

impl WirelessTerminalKind {
    pub fn standard() -> Self {
        Self::Standard { range: 16 }
    }

    pub fn advanced() -> Self {
        Self::Advanced {
            range: 64,
            cross_dimension: true,
        }
    }

    /// Returns `true` if a player at `player_pos` in `player_dim` can access a terminal at `terminal_pos` in `terminal_dim`.
    pub fn can_access(
        &self,
        player_pos: BlockPos,
        player_dim: &str,
        terminal_pos: BlockPos,
        terminal_dim: &str,
    ) -> bool {
        let same_dim = player_dim == terminal_dim;
        match self {
            WirelessTerminalKind::Standard { range } => {
                same_dim && distance_sq(player_pos, terminal_pos) <= (*range as i64).pow(2)
            }
            WirelessTerminalKind::Advanced {
                range,
                cross_dimension,
            } => {
                if !same_dim {
                    return *cross_dimension;
                }
                distance_sq(player_pos, terminal_pos) <= (*range as i64).pow(2)
            }
        }
    }
}

fn distance_sq(a: BlockPos, b: BlockPos) -> i64 {
    let dx = (a.x - b.x) as i64;
    let dy = (a.y - b.y) as i64;
    let dz = (a.z - b.z) as i64;
    dx * dx + dy * dy + dz * dz
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_wireless_respects_range_and_dimension() {
        let term = WirelessTerminalKind::standard();
        let origin = BlockPos::new(0, 64, 0);

        assert!(term.can_access(BlockPos::new(10, 64, 0), "minecraft:overworld", origin, "minecraft:overworld"));
        assert!(!term.can_access(BlockPos::new(20, 64, 0), "minecraft:overworld", origin, "minecraft:overworld"));
        assert!(!term.can_access(BlockPos::new(0, 64, 0), "minecraft:the_nether", origin, "minecraft:overworld"));
    }

    #[test]
    fn advanced_wireless_allows_cross_dimension() {
        let term = WirelessTerminalKind::advanced();
        let origin = BlockPos::new(0, 64, 0);

        assert!(term.can_access(BlockPos::new(1000, 64, 1000), "minecraft:the_nether", origin, "minecraft:overworld"));
    }
}
