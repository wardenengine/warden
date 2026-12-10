# MP ShootDown

MP ShootDown is a 3D LAN multiplayer first-person shooter built from scratch
with **Rust** and **wgpu**.

The project is also a learning journey into graphics programming, systems
programming, engine architecture, and multiplayer networking. The long-term
goal is to build a lightweight custom game engine and use it to create a
playable multiplayer FPS.

## Status

**Early development**

The current renderer can:

- Create a window with `winit`
- Initialize a GPU with `wgpu`
- Configure and resize the rendering surface
- Run a redraw loop
- Load WGSL shaders
- Create a render pipeline
- Render the first triangle

### Current focus: vertex buffers

The next graphics milestone is moving geometry data from hardcoded shader
positions into GPU vertex buffers, preparing the renderer for 3D geometry.

## Technology stack

| Technology                                           | Purpose                                     |
| ---------------------------------------------------- | ------------------------------------------- |
| [Rust](https://www.rust-lang.org/)                   | Core programming language                   |
| [wgpu](https://wgpu.rs/)                             | Cross-platform graphics API abstraction     |
| WGSL                                                 | GPU shader language                         |
| [winit](https://github.com/rust-windowing/winit)     | Window creation and event handling          |
| [pollster](https://github.com/rust-lang/pollster)    | Blocking on asynchronous GPU initialization |
| [anyhow](https://github.com/dtolnay/anyhow)          | Application-level error handling            |
| [env_logger](https://github.com/rust-cli/env_logger) | Logging                                     |

Additional technologies will be introduced as development progresses.

## Getting started

### Prerequisites

- A current stable Rust toolchain, including Cargo
- A graphics driver and GPU backend supported by `wgpu`

Install Rust with [rustup](https://rustup.rs/) if it is not already available.

### Run the project

From the repository root:

```bash
cargo run
```

The application opens a window and starts the renderer. To see runtime logs,
set `RUST_LOG`, for example:

```bash
RUST_LOG=info cargo run
```

### Useful development commands

```bash
# Check the project without producing an executable
cargo check

# Format the source code
cargo fmt

# Build an optimized release executable
cargo build --release
```

## Project structure

```text
MP-ShootDown/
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

The structure will evolve as the engine and game systems grow.

## Roadmap

### Phase 1 — Graphics foundation

- [x] Initialize `wgpu`
- [x] Create a rendering surface
- [x] Configure the render loop
- [x] Load WGSL shaders
- [x] Create a render pipeline
- [x] Render a triangle

### Phase 2 — Geometry

- [ ] Understand vertex buffers
- [ ] Implement vertex structures
- [ ] Upload vertex data to the GPU
- [ ] Configure vertex attributes
- [ ] Render a 3D cube
- [ ] Introduce index buffers

### Phase 3 — 3D rendering

- [ ] Camera system
- [ ] Transformations
- [ ] Projection and view matrices
- [ ] Depth buffering
- [ ] Basic lighting
- [ ] Texture mapping

### Phase 4 — Engine foundations

- [ ] Game loop architecture
- [ ] Entity and component organization
- [ ] Input handling
- [ ] Asset loading
- [ ] Scene management

### Phase 5 — Gameplay

- [ ] Player controller
- [ ] FPS camera
- [ ] Collision detection
- [ ] Weapon system
- [ ] Shooting mechanics
- [ ] Basic maps

### Phase 6 — Multiplayer

- [ ] LAN connection
- [ ] Host-authoritative networking
- [ ] Player synchronization
- [ ] Movement interpolation
- [ ] Shooting synchronization
- [ ] Multiplayer testing

### Phase 7 — Polish

- [ ] Sound effects
- [ ] Animations
- [ ] UI
- [ ] Optimization
- [ ] Testing and bug fixing

## Development philosophy

- Build the engine from scratch instead of relying on an existing game engine.
- Understand the underlying concepts rather than blindly copying
  implementations.
- Keep the engine focused on the requirements of the game.
- Prioritize working features over unnecessary complexity.
- Develop incrementally and test every milestone.

## Goal

Create a playable 3D LAN multiplayer FPS with a custom Rust-based engine.

MP ShootDown is both a game-development experiment and a long-term learning
project focused on graphics programming, systems programming, and multiplayer
architecture.
