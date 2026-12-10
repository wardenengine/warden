# Warden Engine

Warden Engine is an experimental game engine written in Rust with `wgpu`.

## Status

Early development.

The engine currently:

- Creates a window with `winit`
- Initializes a GPU with `wgpu`
- Configures and resizes a rendering surface
- Runs a redraw loop
- Loads a WGSL shader
- Creates a render pipeline
- Draws a triangle

## Technology

- Rust
- wgpu
- WGSL
- winit
- pollster
- anyhow
- env_logger

## Getting Started

### Requirements

- Stable Rust toolchain with Cargo
- A graphics driver and backend supported by `wgpu`

### Run

```bash
cargo run
```

To enable runtime logs:

```bash
RUST_LOG=info cargo run
```

### Development Commands

```bash
cargo check
cargo fmt
cargo build --release
```

## Project Structure

```text
warden/
├── Cargo.toml
├── Cargo.lock
├── README.md
└── src/
    ├── main.rs
    └── graphics/
        ├── mod.rs
        ├── gfx.rs
        └── shaders/
            └── triangle.wgsl
```

## License

See [LICENSE](LICENSE).
