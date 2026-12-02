# Tom's Simple Storage — Horizon Native Mod

A Rust rewrite of [Tom's Simple Storage Mod](https://github.com/tom5454/Toms-Storage) for **Horizon** (Minecraft: Java Edition rewritten in Rust), packaged as a Horizon Native Mod (`.hmod`).

## Structure
- `horizon-mod.toml` — Horizon mod manifest
- `Cargo.toml` — Rust crate configuration (`horizon-mod-api`)
- `assets/toms_storage/` — Extracted blockstates, models, textures, and lang files
- `data/toms_storage/` — Extracted recipes, loot tables, advancements, and tags
- `src/` — Rust implementation of storage network, terminals, filters, and blocks

## Building & Running
1. Install the Rust toolchain (`rustup`).
2. Package or load the directory in the **Horizon Launcher** as a Native Mod.
