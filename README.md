# r-fuzy 🔍

**r-fuzy** is a terminal fuzzy file finder built with **Rust** + **Ratatui** + **crossterm**. It scans your project directory in real-time and lets you filter files by typing — all inside a TUI with a live preview pane.

## Features

- **Background file scanning** — directory tree is walked in a background thread; files appear as they're found
- **Case-insensitive fuzzy filter** — start typing and results narrow instantly
- **Preview panel** — view file contents in the right pane
- **Smart directory skipping** — automatically skips `target`, `.git`, and `node_modules`
- **2MB preview limit** — large files show a warning instead of blocking the UI
- **Full keyboard navigation** — arrow keys, page up/down, query editing

## Keybindings

| Key | Action |
|---|---|
| `↑` / `↓` | Navigate file list |
| `PgUp` / `PgDn` | Scroll preview |
| `Backspace` | Delete last query character |
| `Esc` / `q` | Quit |
| (any other char) | Type into search query |

## Install & Run

```bash
# Build release binary (recommended)
cargo build --release
./target/release/fzf-rust

# Or run directly
cargo run
```

## Requirements

- **Rust 1.85+** (edition 2024)
- A terminal with true color support (most modern terminals)

## Development

```bash
cargo fmt        # format code
cargo clippy     # lint
cargo test       # run tests
```

## License

MIT — see [`LICENSE`](./LICENSE).

Built by [wanto-production](mailto:ikwansatria3974@gmail.com).
