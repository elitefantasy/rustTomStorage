/// All blocks in Tom's Simple Storage Mod.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockId {
    InventoryConnector,
    StorageTerminal,
    CraftingTerminal,
    InventoryCable,
    InventoryCableFramed,
    InventoryCableConnector,
    InventoryCableConnectorFramed,
    InventoryProxy,
    InventoryInterface,
    BasicInventoryHopper,
    LevelEmitter,
    OpenCrate,
    FilingCabinet,
    Trim,
    PaintedTrim,
}

impl BlockId {
    pub const fn all() -> &'static [BlockId] {
        &[
            BlockId::InventoryConnector,
            BlockId::StorageTerminal,
            BlockId::CraftingTerminal,
            BlockId::InventoryCable,
            BlockId::InventoryCableFramed,
            BlockId::InventoryCableConnector,
            BlockId::InventoryCableConnectorFramed,
            BlockId::InventoryProxy,
            BlockId::InventoryInterface,
            BlockId::BasicInventoryHopper,
            BlockId::LevelEmitter,
            BlockId::OpenCrate,
            BlockId::FilingCabinet,
            BlockId::Trim,
            BlockId::PaintedTrim,
        ]
    }

    pub const fn registry_name(self) -> &'static str {
        match self {
            BlockId::InventoryConnector => "toms_storage:inventory_connector",
            BlockId::StorageTerminal => "toms_storage:storage_terminal",
            BlockId::CraftingTerminal => "toms_storage:crafting_terminal",
            BlockId::InventoryCable => "toms_storage:inventory_cable",
            BlockId::InventoryCableFramed => "toms_storage:inventory_cable_framed",
            BlockId::InventoryCableConnector => "toms_storage:inventory_cable_connector",
            BlockId::InventoryCableConnectorFramed => "toms_storage:inventory_cable_connector_framed",
            BlockId::InventoryProxy => "toms_storage:inventory_proxy",
            BlockId::InventoryInterface => "toms_storage:inventory_interface",
            BlockId::BasicInventoryHopper => "toms_storage:basic_inventory_hopper",
            BlockId::LevelEmitter => "toms_storage:level_emitter",
            BlockId::OpenCrate => "toms_storage:open_crate",
            BlockId::FilingCabinet => "toms_storage:filing_cabinet",
            BlockId::Trim => "toms_storage:trim",
            BlockId::PaintedTrim => "toms_storage:painted_trim",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_blocks_have_toms_storage_namespace() {
        assert_eq!(BlockId::all().len(), 15);
        for block in BlockId::all() {
            assert!(block.registry_name().starts_with("toms_storage:"));
        }
    }
}
