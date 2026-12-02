pub mod automation;
pub mod blocks;
pub mod filter;
pub mod network;
pub mod proxy;
pub mod terminal;
pub mod ui_screen;
pub mod wireless;

use blocks::BlockId;
use horizon_native_abi::{Host, NativeMod, State, export_mod};

/// Entry point for the Tom's Simple Storage Horizon Native Mod.
pub struct TomsStorageMod {
    pub mod_id: &'static str,
}

impl Default for TomsStorageMod {
    fn default() -> Self {
        Self::new()
    }
}

impl TomsStorageMod {
    pub const MOD_ID: &'static str = "toms_storage";

    pub fn new() -> Self {
        Self {
            mod_id: Self::MOD_ID,
        }
    }

    /// Called by Horizon when registering blocks, items, and block entities.
    pub fn on_register_content(&self) -> Vec<&'static str> {
        BlockId::all().iter().map(|b| b.registry_name()).collect()
    }
}

impl NativeMod for TomsStorageMod {
    fn new(host: &mut Host) -> Self {
        let m = Self::new();
        host.log(&format!(
            "[toms_storage] Loaded Tom's Simple Storage ({} blocks)",
            m.on_register_content().len()
        ));
        m
    }

    fn tick(&mut self, _host: &mut Host, _game: &State) {}
}

export_mod!(TomsStorageMod);
