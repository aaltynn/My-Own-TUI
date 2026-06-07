# My Own TUI - Lightweight Todo List

A lightweight Terminal User Interface (TUI) todo list application built in Rust with minimal memory footprint and responsive performance.

## Features

- **Simple Todo Management**: Create, complete, and delete todos directly in the terminal
- **Lightweight**: Built with Rust for optimal memory efficiency
- **Dynamic Responsive UI**: Real-time keyboard input with smooth interactions
- **Vim-style Navigation**: Use familiar vim keybindings alongside arrow keys
- **Color-coded Status**: Visual indicators for selected items and completion status

## Requirements

- Rust 1.70+ (see `Cargo.toml` edition)

## Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd my_own_tui
```

2. Build and run the project:
```bash
cargo run
```

Or build a release binary with optimizations:
```bash
cargo build --release
./target/release/my_own_tui
```

## Usage

### Keyboard Shortcuts

| Key | Action |
|-----|--------|
| **Enter / Space / A** | Add a new todo item |
| **Up Arrow / k** | Navigate to previous item |
| **Down Arrow / j** | Navigate to next item |
| **e** | Toggle completion status (mark done/undone) |
| **d** | Delete current todo item |
| **q** | Quit the application |

### Example Session

1. Start the app: `cargo run`
2. Press **Enter** to add a new todo
3. Type your task description
4. Press **Enter** to confirm or **Esc** to cancel
5. Use **e** to mark tasks as complete
6. Use **d** to remove tasks
7. Press **q** to exit

## Project Structure

```
my_own_tui/
├── src/
│   └── main.rs          # Main TUI application
├── Cargo.toml           # Project dependencies and metadata
└── README.md            # This file
```

## Dependencies

- **ratatui** (0.30.1): Modern TUI framework for Rust
- **color-eyre** (0.6): Colorful error handling for better debugging

## Performance

The application maintains a lightweight memory footprint by:
- Using stack-allocated data structures where possible
- Efficient event handling without async overhead
- Minimal dependency footprint
- Direct terminal control via Crossterm (through ratatui)

## Development

### Building from Source

```bash
# Debug build (faster compilation)
cargo build

# Release build (optimized)
cargo build --release
```

### Running Tests (if added)

```bash
cargo test
```

## Future Enhancements

Potential improvements for future versions:
- Persistent storage (save/load todos from disk)
- Categories/tags for organizing todos
- Due dates and reminders
- Configuration file support
- Multi-list management

## License

[Add your license here]

## Author

Created as a learning project for building lightweight TUI applications in Rust.
