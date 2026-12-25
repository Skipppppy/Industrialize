# Industrialize

## Русский

### Что это такое

Industrialize — разрабатываемая игра на Rust с использованием игрового движка Bevy. Проект разделяет Launcher, Foundation, общую симуляционную библиотеку и модификации. Игра рассчитана на Windows и Linux.

### Сборка

**Требования:**
- Windows или Linux.
- Установленный Rust toolchain с Cargo.
- Git.

Из корневой папки репозитория выполните:

```bash
cargo build --release --workspace
```

Собранные файлы появятся в `target/release/`.

Основные файлы сборки:

| Компонент | Windows | Linux |
|---|---|---|
| Launcher | `launcher.exe` | `launcher` |
| Foundation | `foundation.dll` | `libfoundation.so` |
| Foundation Runtime | `foundation_runtime.dll` | `libfoundation_runtime.so` |
| Foundation Registry | `foundation_registry.dll` | `libfoundation_registry.so` |
| Industrialize Base Mod | `industrialize.dll` | `libindustrialize.so` |

Для проверки проекта выполните:

```bash
cargo test --workspace
```

### Структура установленной игры

После сборки файлы необходимо разместить в папке игры.

Пример для Windows:

```text
Industrialize/
├── launcher.exe
├── config.toml
├── foundation/
│   ├── foundation.dll
│   └── lib/
│       ├── foundation_runtime.dll
│       ├── foundation_registry.dll
│       └── другие необходимые DLL
├── modification/
│   └── industrialize/
│       ├── mod.toml
│       ├── industrialize.dll
│       └── assets/
└── profiles/
```

Пример для Linux:

```text
Industrialize/
├── launcher
├── config.toml
├── foundation/
│   ├── libfoundation.so
│   └── lib/
│       ├── libfoundation_runtime.so
│       ├── libfoundation_registry.so
│       └── другие необходимые .so
├── modification/
│   └── industrialize/
│       ├── mod.toml
│       ├── libindustrialize.so
│       └── assets/
└── profiles/
```

Назначение папок и файлов:

- `launcher.exe` / `launcher` — точка входа приложения.
- `foundation/` — основная библиотека Foundation.
- `foundation/lib/` — библиотеки подсистем Foundation и необходимые им динамические библиотеки.
- `modification/` — установленные модификации. Каждая модификация располагается в отдельной папке и содержит `mod.toml`, а при необходимости — Native-библиотеку и `assets/`.
- `config.toml` — конфигурация приложения.
- `profiles/` — папка профилей.

Исходный код Base Mod находится в каталоге `industrialize/` репозитория. Для установки скопируйте `mod.toml` и `assets/` в `modification/industrialize/`, а собранную Native-библиотеку поместите туда же.

Исходную папку `src/` копировать в установленную игру не нужно.

### Лицензия

Исходный код Industrialize распространяется по лицензии **PolyForm Noncommercial 1.0.0**.

Лицензия разрешает использовать, изменять и распространять проект в некоммерческих целях на её условиях. Коммерческое использование без отдельного разрешения правообладателя не допускается.

При распространении необходимо приложить текст лицензии или ссылку на неё и сохранить уведомление:

`Required Notice: Copyright (c) 2026 Industrialize`

Зависимости и сторонние материалы могут иметь собственные лицензии.

Текст лицензии: https://polyformproject.org/licenses/noncommercial/1.0.0

---

## English

### What is Industrialize?

Industrialize is a game in development, written in Rust and built with the Bevy game engine. The project separates the Launcher, Foundation runtime, reusable simulation library, and game modifications. The supported platforms are Windows and Linux.

### Building

**Requirements:**
- Windows or Linux.
- Rust toolchain with Cargo.
- Git.

Run this command from the repository root:

```bash
cargo build --release --workspace
```

Build artifacts will be placed in `target/release/`.

Main build artifacts:

| Component | Windows | Linux |
|---|---|---|
| Launcher | `launcher.exe` | `launcher` |
| Foundation | `foundation.dll` | `libfoundation.so` |
| Foundation Runtime | `foundation_runtime.dll` | `libfoundation_runtime.so` |
| Foundation Registry | `foundation_registry.dll` | `libfoundation_registry.so` |
| Industrialize Base Mod | `industrialize.dll` | `libindustrialize.so` |

To test the workspace, run:

```bash
cargo test --workspace
```

### Installed game directory

After building, place the files in the game directory.

Windows example:

```text
Industrialize/
├── launcher.exe
├── config.toml
├── foundation/
│   ├── foundation.dll
│   └── lib/
│       ├── foundation_runtime.dll
│       ├── foundation_registry.dll
│       └── other required DLLs
├── modification/
│   └── industrialize/
│       ├── mod.toml
│       ├── industrialize.dll
│       └── assets/
└── profiles/
```

Linux example:

```text
Industrialize/
├── launcher
├── config.toml
├── foundation/
│   ├── libfoundation.so
│   └── lib/
│       ├── libfoundation_runtime.so
│       ├── libfoundation_registry.so
│       └── other required .so files
├── modification/
│   └── industrialize/
│       ├── mod.toml
│       ├── libindustrialize.so
│       └── assets/
└── profiles/
```

Directory and file purposes:

- `launcher.exe` / `launcher` — application entry point.
- `foundation/` — the main Foundation library.
- `foundation/lib/` — Foundation subsystem libraries and their required dynamic dependencies.
- `modification/` — installed modifications. Each modification has its own directory containing `mod.toml` and, when needed, a Native library and `assets/`.
- `config.toml` — application configuration.
- `profiles/` — profile storage.

The Base Mod source code is located in the repository's `industrialize/` directory. To install it, copy `mod.toml` and `assets/` into `modification/industrialize/`, then place the built Native library in the same directory.

The source `src/` directory is not required in the installed game.

### License

Industrialize source code is licensed under the **PolyForm Noncommercial License 1.0.0**.

The license permits the use, modification, and redistribution of the project for noncommercial purposes under its terms. Commercial use requires separate permission from the copyright holder.

When redistributing the project, include the license text or its URL and preserve this notice:

`Required Notice: Copyright (c) 2026 Industrialize`

Third-party dependencies and assets may be subject to their own licenses.

License: https://polyformproject.org/licenses/noncommercial/1.0.0
