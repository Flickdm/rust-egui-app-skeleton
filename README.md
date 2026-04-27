# egui-test

A Rust desktop application template built with **egui** and **eframe** using the **Model-View-Controller (MVC)** architecture. Designed to help you quickly prototype and build cross-platform desktop applications in Rust.

## Features

- **MVC Architecture** — Clean separation of concerns with dedicated `model`, `controller`, and `view` modules
- **egui Integration** — Immediate mode GUI powered by [egui](https://github.com/emilk/egui) with [eframe](https://github.com/emilk/egui/tree/master/crates/eframe) for window management
- **Theming** — Light/dark mode support via `theme` and `theme_mode` modules
- **Panel System** — Extensible panel architecture with sidebar, top bar, and content panels (home, counter, settings)
- **Event System** — Centralized event handling via `view/event.rs`
- **Menu Support** — Application menu bar via `view/menu.rs`

## Project Structure

```
src/
├── main.rs          # Entry point: launches the egui application
├── app.rs           # Top-level MyApp struct bridging MVC layers
├── model/           # Application data and state
├── controller/      # Business logic and state management
└── view/            # UI components
    ├── mod.rs       # View orchestration
    ├── event.rs     # Event types and handling
    ├── menu.rs      # Menu bar implementation
    ├── theme.rs     # Theme definitions
    ├── theme_mode.rs# Light/dark mode toggle
    └── panels/      # Individual UI panels
        ├── mod.rs
        ├── home.rs
        ├── counter.rs
        ├── settings.rs
        ├── sidebar.rs
        └── top_bar.rs
```

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (edition 2024)
- [Cargo](https://doc.rust-lang.org/cargo/)

### Build & Run

```bash
cargo run
```

### Build for Release

```bash
cargo build --release
```

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `egui` | 0.34 | Immediate mode GUI framework |
| `eframe` | 0.34 | egui engine and window management |
| `egui_extras` | 0.34 | Extra egui features (SVG, image support) |

## Using This Template

1. Clone this repository
2. Rename the package in `Cargo.toml` to your project name
3. Update the `description` and `authors` fields
4. Remove or replace the panel implementations with your own
5. Start building!

## License

This project is licensed under the [MIT License](LICENSE).
