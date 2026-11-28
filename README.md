# Rustein Island

Group project for the **Advanced Programming** course (A.Y. 2026/2027), implementing the Archipelago game ecosystem in Rust.

**Group Name:** Rustein Island

## Components

| Component | Crate | Description | Status | Contributors |
| :--- | :--- | :--- | :--- | :--- |
| **Chart** | [`rustein-island-chart`](crates/chart) | Deterministic Archipelago game engine | Work in progress | Giorgio Bignotti |
| **Admiralty** | [`rustein-island-admiralty`](crates/admiralty) | Authoritative referee | Not started | — |
| **Ship** | [`rustein-island-ship`](crates/ship) | Autonomous ship | Not started | — |
| **Islands** | [`rustein-island-islands`](crates/islands) | Island implementations | Not started | — |
| **Cartographer** | [`rustein-island-cartographer`](crates/cartographer) | Privileged spectator and interactive game controller | Not started | — |
| **Harness** | [`rustein-island-harness`](crates/harness) | Harness wiring Chart, Admiralty, Ships, Islands, and optional Cartographer | Not started | — |

## Workspace Structure

```text
rustein-island/
├── Cargo.toml                  # Workspace definition
└── crates/
    ├── chart/                  # Deterministic Archipelago game engine
    ├── admiralty/              # Authoritative referee
    ├── ship/                   # Autonomous ship
    ├── islands/                # Island implementations
    ├── cartographer/           # Privileged spectator and interactive controller
    └── harness/                # Integration binary wiring all components
```

## Building & Checking

This workspace uses Rust 2024 edition and shares common types from `ap-2026-common-code`.

```bash
# Build all workspace crates
cargo build --workspace

# Run tests across the workspace
cargo test --workspace

# Run Clippy with pedantic lints
cargo clippy --workspace --all-targets -- -W clippy::pedantic -D warnings

# Check formatting
cargo fmt --all -- --check
```

## Coding Standards & Repository Rules

These principles are enforced across the repository:

- **Crate-level attributes:** Every crate root (`src/lib.rs` or `src/main.rs`) must include:
  ```rust
  #![deny(unsafe_code)]
  #![deny(clippy::pedantic)]
  ```
- **No `unsafe`.**
- **No undocumented panics.** If a function can panic, document it in its doc comment and specify when.
- **Document public items.** Every public item carries a doc comment describing what it guarantees.
- **Formatting:** Configure `rustfmt` in your editor. Before committing, `cargo fmt --all` must pass. If it does not pass and the latest commit is not authored by the current user, make a single commit: `style: format code`.
- **Agent configuration:** Existing rules in [`AGENTS.md`](AGENTS.md) must be kept intact, and [`CLAUDE.md`](CLAUDE.md) must keep `@AGENTS.md` at the top.
