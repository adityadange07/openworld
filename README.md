# Project OpenWorld

A modular, single-player open-world action-adventure built in Rust with Bevy. The project starts as a small playable district and grows through independent ECS plugins and workspace crates.

## Run

Install the Rust stable toolchain and the native build dependencies required by Bevy for your operating system, then run:

```sh
cargo run -p openworld-game
```

Use **W/A/S/D** to move the prototype character around the blockout district. This foundation uses simple transform movement; collision-aware movement and Avian physics are planned for the next controller milestone.

## Workspace

- `game`: application entry point and plugin composition
- `game_core`: shared state, schedule sets, and configuration
- `game_world`: initial district blockout
- `game_player`: prototype movement and follow camera
- `game_ai`, `game_combat`, `game_vehicles`, `game_missions`, `game_inventory`, `game_save`, `game_ui`: isolated plugin boundaries for later features
- `assets`: game content
- `docs`: architecture and development notes

Bevy is pinned to `0.20.1` in the workspace manifest. Keep subsystem dependencies on workspace versions so all crates use the same Bevy types.
