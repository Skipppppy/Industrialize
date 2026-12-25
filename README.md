# Industrialize

Industrialize is an in-development game project written in Rust using the Bevy engine.

The current development goal is to prepare the Foundation runtime and the Industrialize Base Mod for the first playable prototype.

The project separates the application launcher, game process, Foundation runtime, reusable simulation logic, mod interface, and game-specific content.

## Project architecture

### Launcher

`launcher` is the application's entry point and the only executable intended for distribution.

Responsibilities:
- Load and save application configuration.
- Provide the terminal interface and application commands.
- Start and monitor the separate game process.
- Send commands to the game process through IPC.
- Display game process status.
- Handle game process termination.

The Launcher remains active while the game is running. Closing the game does not require closing the Launcher.

The Launcher does not host the Bevy application or load game modifications directly.

### Game Process

The game runs in a separate process started and managed by the Launcher.

Responsibilities:
- Load the Foundation runtime.
- Initialize the Foundation subsystems.
- Initialize and run the Bevy application.
- Receive commands from the Launcher through IPC.
- Shut down the Bevy application and loaded modifications.
- Exit after the runtime has completed its shutdown sequence.

A new game process is created for each game launch. Closing the game releases its process memory and runtime resources. The next launch starts with a fresh process.

### Foundation

Foundation is the reusable game runtime.

The intended installed layout contains the main `foundation.dll` and a `lib/` directory containing independently compiled subsystem DLLs and their required DLL dependencies.

```text
foundation/
├── foundation.dll
└── lib/
    ├── foundation_runtime.dll
    ├── foundation_registry.dll
    └── ...
```

The exact subsystem set may change during development.

Responsibilities:
- Coordinate Foundation subsystem initialization and shutdown.
- Run the Bevy application.
- Discover installed modifications and read their manifests.
- Resolve dependencies, conflicts, and mod loading order.
- Create mod instances and assign runtime IDs.
- Maintain the mod Registry and command namespaces.
- Load Native Rust libraries through the ABI defined by `mod_api`.
- Call Native mod lifecycle functions: `initialize`, `register`, and `shutdown`.
- Load item data from installed modifications and expose the combined database to Bevy.

Foundation coordinates the runtime, while independently compiled subsystems provide specific functionality.

Industrialize-specific content and gameplay definitions belong in the Industrialize Base Mod rather than in reusable Foundation components.

### Simulation (`sim`)

`sim` is an independent Rust library. It does not depend on Bevy, Foundation, or Launcher.

Current responsibilities include:
- Shared mathematical and simulation types.
- Data structures for game content.
- RON deserialization and validation for item categories and item definitions.
- Combining item data from multiple modifications.
- Resolving item model and icon paths within the owning modification's assets directory.

Simulation logic and data definitions should remain reusable without requiring a Bevy `World`.

### Mod API (`mod_api`)

`mod_api` defines the contracts shared by Foundation and Native Rust modifications.

It currently provides:
- Mod metadata and manifest structures.
- API and ABI version information.
- Compatibility, dependency, and conflict definitions.
- ABI-stable Native mod lifecycle interfaces.

Native libraries execute inside the game process and must be treated as trusted code. Ordinary Bevy and Rust types must not be passed directly across the Native ABI boundary.

### IPC (`ipc`)

`ipc` defines the communication contract between Launcher and the game process.

Its intended responsibilities:
- Define commands sent by Launcher.
- Define responses returned by the game process.
- Represent game process states.
- Provide a transport abstraction for inter-process communication.

The crate currently contains message definitions only. The actual transport and integration with Launcher and Foundation are not yet implemented.

The intended transport uses Windows Named Pipes and Unix Domain Sockets on Linux. IPC does not require network communication or TCP/IP.

### Industrialize Base Mod

`industrialize` is the Cargo package containing the source code of the Base Mod.

It is built as both `cdylib` and `rlib`. On Windows, the Native build produces `industrialize.dll`.

The Base Mod contains Industrialize-specific content, data definitions, assets, and eventually scenario-specific logic.

The intended design is primarily data-driven:
- Declarative data defines items, buildings, recipes, planets, and other content.
- World-generation settings define generation parameters.
- Rust simulation and runtime systems implement the actual mechanics.
- Future scripting support may provide scenario logic and event-driven behavior.

The Base Mod is a required part of Industrialize and is not intended to be replaced by an arbitrary third-party mod.

## Mod system

Installed modifications are stored in separate directories under `modification/`. Each installed mod has its own `mod.toml` manifest.

The project currently defines these mod types:

| Type | Meaning |
|---|---|
| `data` | Data definitions and assets without executable logic. |
| `code` | Executable logic, including supported Native or scripting implementations. |
| `hybrid` | A combination of data, assets, and executable logic. |

The mod type describes the contents of a mod. Foundation determines how supported content is loaded; the type does not itself select a specific loader.

Example installed layout:

```text
Industrialize/
├── launcher.exe
├── config.toml
├── foundation/
│   ├── foundation.dll
│   └── lib/
│       ├── foundation_runtime.dll
│       ├── foundation_registry.dll
│       └── ...
├── modification/
│   ├── industrialize/
│   │   ├── mod.toml
│   │   ├── industrialize.dll
│   │   └── assets/
│   │       └── data/
│   │           └── items/
│   │               ├── categories.ron
│   │               └── items/
│   │                   └── building_plan.ron
│   └── example_mod/
│       ├── mod.toml
│       └── assets/
└── profiles/
```

The source project at the repository root (`industrialize/`) and the installed runtime copy (`modification/industrialize/`) serve different purposes. The source project is compiled; its manifest, Native library, and runtime assets are copied into the installed mod directory for Foundation to discover.

### Mod identity

- The manifest `id` is a string used to identify a mod package and resolve dependencies.
- Foundation assigns each loaded instance a numeric runtime ID.
- The Base Mod `industrialize` receives runtime ID `0`.
- Other loaded instances receive subsequent runtime IDs.
- `allow_multiple` controls whether multiple runtime instances of one mod package are permitted.
- Command namespaces identify individual runtime instances.

## Game data and Data Loader

Game content is defined separately from executable logic. RON is currently used for item categories and item definitions.

### Current item data format

The item data directory is organized as follows:

```text
assets/
├── data/
│   └── items/
│       ├── categories.ron
│       └── items/
│           └── building_plan.ron
├── models/
│   └── items/
│       └── building_plan.glb
└── textures/
    └── items/
        └── building_plan.png
```

`categories.ron` defines item categories. Each item definition contains:
- A composite ID consisting of `parent` and `sub`.
- Name and description.
- Quantity and durability settings.
- Additional typed tags.
- Optional model and icon paths.
- Model scale and fallback hitbox radius.

The item loader in `sim` currently:
- Reads item categories from `categories.ron`.
- Reads `.ron` item definition files from the mod's `items/` directory.
- Loads item data from multiple installed modifications in mod loading order.
- Combines all loaded categories and items into one `item_database`.
- Validates category IDs and item IDs for duplicates.
- Validates that each item refers to an existing category.
- Validates required numeric values and basic item properties.
- Resolves optional model and icon paths relative to the owning mod's `assets/` directory.
- Rejects invalid paths that escape the owning assets directory and reports missing assets.

Foundation collects the item data directories from the loaded mod Registry, calls the `sim` loader, stores the resulting `item_database`, and makes a clone available to Bevy through the `foundation_game_data` resource.

The current Data Loader supports item categories and items only. It is not yet a general loader for buildings, planets, star systems, recipes, weather, or other gameplay data. Those data types will be introduced when the corresponding gameplay systems are implemented.

## Development

### Requirements

- Rust toolchain with Cargo.
- Git.

### Check and test the workspace

```bash
cargo fmt --all
cargo check --workspace
cargo test --workspace
```

### Build the Launcher

```bash
cargo build -p launcher
```

### Build the Base Mod Native library

```bash
cargo build -p industrialize
```

On Windows, the debug library is produced at:

```text
target/debug/industrialize.dll
```

For local runtime testing, the installed Base Mod directory must contain its `mod.toml`, the compiled `industrialize.dll`, and its runtime `assets/` directory under `modification/industrialize/`.

### Run the Launcher

```bash
cargo run -p launcher
```

Available terminal commands include:

| Command | Action |
|---|---|
| `launch` | Start the game process and initialize the game runtime. |
| `stop` | Request graceful game shutdown through IPC. Implementation pending. |
| `status` | Show the game process status. |
| `settings` | Open application settings. |
| `info` | Show project and engine information. |
| `help` | Show available commands. |
| `exit` | Exit the Launcher and handle the active game process. |

## Current limitations

- The first playable Base Mod prototype is not yet implemented.
- The Data Loader currently supports item categories and item definitions only.
- The Native Mod API currently focuses on lifecycle entry points; the gameplay-facing API is still to be designed and implemented.
- The IPC crate currently defines message types only; transport and process integration are pending.
- The Foundation subsystem DLL loading and installed distribution layout are still under development.
- Graceful remote shutdown through the Launcher is not yet implemented.
- A general-purpose event system, Lua runtime, full Mod SDK, and Game Updater are postponed until there is a concrete need.
- The Game Updater is intentionally deferred until after the first Base Mod prototype.

## Roadmap to the first Base Mod prototype

The first prototype is intended to be one connected playable slice. It must include a prepared tutorial location with a map and basic mechanics; data-driven generation of star systems and planets; construction; basic player survival; a tick-based day/night cycle; weather; crafting; and processing machinery that can automatically connect to compatible pipes and machines.

### Completed work

- [x] Establish the workspace separation: Launcher, Foundation, `sim`, `mod_api`, and Base Mod.
- [x] Implement mod discovery, manifest parsing, validation, dependency and conflict resolution, and loading order.
- [x] Implement mod instances, runtime IDs, command namespaces, and the mod Registry.
- [x] Implement Native library loading and lifecycle calls through `abi_stable`.
- [x] Run Bevy from the Foundation runtime.
- [x] Define item categories and item definitions in `sim`.
- [x] Load RON item data from multiple mods into a combined item database.
- [x] Validate item and category IDs, category references, and basic item values.
- [x] Resolve and validate item model and icon paths relative to each mod's assets directory.
- [x] Expose the loaded item database to Bevy through a Foundation resource.
- [x] Confirm that the current Launcher startup and local `launch` flow complete without visible runtime errors.

### Required for the first prototype

#### Foundation and Base Mod integration

- [ ] Complete the minimal gameplay-facing Native Mod API so Base Mod can register and run gameplay logic without passing Bevy internals across the ABI.
- [ ] Connect Base Mod lifecycle and gameplay registration to the Bevy application.
- [ ] Provide the minimum asset access needed by gameplay systems.
- [ ] Ensure loading failures shut down already initialized Native mods cleanly.

#### Launcher and game process

- [ ] Complete separate game process startup and lifecycle management.
- [ ] Implement IPC transport for Windows Named Pipes and Linux Unix Domain Sockets.
- [ ] Connect IPC commands to the game process.
- [ ] Implement graceful `stop` handling and shutdown confirmation.
- [ ] Ensure the Launcher handles unexpected game process termination.

#### Foundation subsystem architecture

- [ ] Complete the main Foundation DLL and subsystem DLL loading pipeline.
- [ ] Establish the installed `foundation/` and `foundation/lib/` layout.
- [ ] Implement reliable subsystem initialization, dependency handling, and shutdown.

#### Tutorial location and map

- [ ] Create the first tutorial location and its playable map.
- [ ] Add the tutorial starting setup, initial objectives, and interactions that introduce the basic mechanics.

#### Star system and planet generation

- [ ] Define star systems, planets, and their generation parameters in data files.
- [ ] Keep generation arguments in those data definitions instead of hardcoding prototype content in the generator.
- [ ] Implement generation logic in `sim` and connect generated results to Bevy for rendering.

#### Construction

- [ ] Implement building definitions and the minimum construction data required by the prototype.
- [ ] Implement aiming, placement previews, confirmation, cancellation, and placement validation.
- [ ] Implement the basic building placement flow in the tutorial location.

#### Player survival

- [ ] Implement basic player health.
- [ ] Implement hunger.
- [ ] Implement thirst.

#### Day/night and simulation ticks

- [ ] Implement game time and a tick-based simulation clock.
- [ ] Implement the day/night cycle driven by game time and simulation ticks.

#### Weather

- [ ] Define the weather data and parameters required by the prototype.
- [ ] Implement basic weather states, transitions, and their effects as a separate gameplay system.

#### Crafting and processing machinery

- [ ] Define crafting recipes and implement the basic crafting flow.
- [ ] Implement processing machines as placeable buildings with inputs, outputs, and processing behavior.
- [ ] Define compatible machine ports and pipe connection data.
- [ ] Implement automatic connection of compatible machine ports and pipes.
- [ ] Implement the pipe-placement interaction: when the player aims at a barrel's pipe input with a pipe in the building plan and clicks, the pipe preview attaches to that input and follows the player's aim until placement is confirmed or cancelled.
- [ ] Validate connections and prevent incompatible or invalid connections.

#### Prototype integration

- [ ] Connect the tutorial, generated star system and planet, construction, survival, time, weather, crafting, and processing systems into one playable session.
- [ ] Verify that the first prototype can be launched and played through the Launcher.

The Game Updater, Lua runtime, general-purpose event system, full Mod SDK, and broader modding features are intentionally outside this first-prototype milestone unless implementation reveals a concrete need.

## License

Copyright (c) 2026 Industrialize

This project is licensed under the **PolyForm Noncommercial License 1.0.0**.

The license permits noncommercial use, modification, and distribution under its terms. Commercial use is not permitted without separate permission from the copyright holder.

License text: https://polyformproject.org/licenses/noncommercial/1.0.0

Required notice:

```text
Required Notice: Copyright (c) 2026 Industrialize
```

Third-party dependencies, libraries, and assets may be distributed under different licenses. Their respective license terms must be checked separately.

