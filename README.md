# Industrialize

Industrialize is an open-source game project written in Rust using the Bevy engine.

The project is designed around a modular architecture that separates the game runtime, simulation logic, modding interface, and application launcher.

## Architecture

The project consists of several independent components.

### Launcher

The Launcher is the main application entry point.

Responsibilities:
- Application initialization and configuration.
- Starting and managing the Foundation runtime.
- Managing installed mods and profiles.
- Handling updates and application settings.

### Foundation

Foundation is the core game runtime, implemented as a Rust library and linked directly into the Launcher.

Responsibilities:
- Bevy-based runtime and rendering.
- Mod discovery and loading.
- Mod lifecycle management.
- Registry and event systems.
- Script execution.
- Resource management.
- Communication between game systems and mods.

Foundation is designed to provide a common runtime for both built-in and third-party functionality.

### Simulation (`sim`)

An independent Rust library containing game simulation logic.

Responsibilities:
- Mathematics and calculations.
- Physics and simulation.
- Procedural generation.
- Game data structures and rules.

The simulation layer does not depend on Bevy. This allows its logic to be reused independently of the rendering engine.

### Mod API (`mod_api`)

Defines the public interface and compatibility contracts for mods.

Responsibilities:
- Mod metadata and manifests.
- API and ABI versioning.
- Dependency and conflict definitions.
- Mod lifecycle interfaces.
- Stable interfaces for native Rust modules.

The API is designed to separate mod implementations from Foundation internals.

### Mod SDK (`mod_sdk`)

Provides tools and shared functionality for mod developers.

Its purpose is to simplify mod creation and ensure compatibility with the defined modding interfaces.

### Industrialize Base Mod

Industrialize is the project's base mod.

It contains game-specific functionality and content that is not part of the Foundation runtime itself.

This separation allows the core runtime to remain independent of individual game mechanics.

## Modding System

Industrialize uses a modular system with several types of mods.

| Type | Description |
|---|---|
| Data | TOML configuration files and assets |
| Script | Lua scripts and assets |
| Native | Compiled Rust dynamic libraries |
| Hybrid | Combination of Data, Script, and Native components |

Each installed mod has its own directory and manifest.

Example:

```text
modification/
├── industrialize/
│   ├── mod.toml
│   ├── industrialize.dll
│   ├── data/
│   ├── scripts/
│   └── assets/
└── example_mod/
    ├── mod.toml
    └── assets/
```

The `mod.toml` manifest defines metadata, compatibility requirements, dependencies, and conflicts.

Mods are discovered and validated by Foundation before their contents are loaded.

Native mods use the ABI contract defined by `mod_api`. Native libraries execute within the application's process and must be treated as trusted code.

## Development

### Requirements

- Rust toolchain
- Cargo
- Git

### Build

Clone the repository:

```bash
git clone https://github.com/Skipppppy/Industrialize.git
cd Industrialize
```

Check the workspace:

```bash
cargo check --workspace
```

Run tests:

```bash
cargo test --workspace
```

Build the project:

```bash
cargo build --release
```

### Working with individual components

Check a specific package:

```bash
cargo check -p foundation
cargo check -p sim
cargo check -p mod_api
```

Run tests for a specific package:

```bash
cargo test -p sim
cargo test -p mod_api
```

## Design Principles

- **Modularity:** Keep runtime, simulation, and game-specific functionality separate.
- **Extensibility:** Support different mod types through a common interface.
- **Independence:** Keep simulation logic independent of Bevy.
- **Compatibility:** Use explicit API and ABI versioning.
- **Open source:** Keep the codebase available for inspection, modification, and reuse.

## License

The project's source code is licensed under the MIT License.

Third-party assets and dependencies may have their own licensing terms. Check their respective licenses before redistribution or modification.
