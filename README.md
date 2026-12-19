# WARDEN Engine

An experimental game engine written from scratch in **Rust** using **wgpu**.

WARDEN is a custom game engine focused on learning graphics programming, rendering, engine architecture, and systems programming. Its initial goal is to provide the foundation for **MP ShootDown**, a 3D LAN multiplayer first-person shooter.

## Status

**Early development**

WARDEN currently has a working 3D rendering foundation.

Implemented features:

- [x] Window creation using `winit`
- [x] GPU initialization using `wgpu`
- [x] Surface configuration and resizing
- [x] Render loop
- [x] WGSL shader loading
- [x] Render pipeline creation
- [x] Vertex buffers and vertex attributes
- [x] Index buffers and indexed drawing
- [x] Basic 3D cube geometry
- [x] Depth buffering and depth testing
- [x] 3D coordinate system (right-handed, Y-up, -Z forward)
- [x] Camera view matrix
- [x] Perspective projection matrix
- [x] Camera uniform buffer and bind group
- [x] Camera projection updates when resizing the window
- [x] Temporary model rotation in WGSL to verify 3D rendering

### Current Development Focus

**Model Transformations**

Moving model transformations from hardcoded WGSL code into Rust.

The next steps include:

- [ ] Implement model uniform data
- [ ] Generate model matrices using `glam`
- [ ] Upload model matrices to the GPU
- [ ] Implement reusable object transformations
- [ ] Support object translation, rotation, and scaling

## Technology

| Technology  | Purpose                                    |
| ----------- | ------------------------------------------ |
| Rust        | Core programming language                  |
| wgpu 31.0.1 | Graphics API abstraction                   |
| WGSL        | GPU shader language                        |
| winit       | Window creation and event handling         |
| glam        | Vector, quaternion, and matrix mathematics |
| bytemuck    | GPU-compatible data conversion             |
| pollster    | Blocking on asynchronous initialization    |
| anyhow      | Error handling                             |
| env_logger  | Logging                                    |

Additional technologies will be introduced as development progresses.

## Getting Started

### Requirements

- Rust toolchain
- Cargo
- A GPU and graphics driver supporting the required wgpu backend

### Run

Clone the repository:

```bash
git clone https://github.com/wardenengine/warden.git
cd warden
cargo run
```

### Development Commands

Build:

```bash
cargo build
```

Check for compilation errors:

```bash
cargo check
```

## Project Structure

```text
warden/
├── AUTHORS.md
├── Cargo.lock
├── Cargo.toml
├── index.html
├── LICENSE
├── README.md
├── docs/
│   └── images/
│       └── cube-render.png
└── src/
    ├── app.rs
    ├── main.rs
    ├── graphics/
    │   ├── gfx.rs
    │   ├── mod.rs
    │   ├── texture.rs
    │   └── shaders/
    ├── math/
    │   ├── mod.rs
    │   └── transform.rs
    └── scene/
        ├── camera.rs
        ├── entity.rs
        └── mod.rs
```

The project structure is organized into separate modules for graphics, mathematics, and scene management. It may evolve as the engine grows.

## Development Roadmap

### Phase 1 — Graphics Foundation

- [x] Initialize wgpu
- [x] Create a rendering surface
- [x] Configure the render loop
- [x] Load WGSL shaders
- [x] Create a render pipeline
- [x] Render a triangle
- [x] Implement vertex buffers
- [x] Implement index buffers
- [x] Render basic 3D geometry
- [x] Implement depth buffering

### Phase 2 — Camera and Transformations

- [x] Establish a 3D coordinate system
- [x] Implement camera view matrix
- [x] Implement perspective projection
- [x] Integrate camera uniforms with the GPU
- [x] Implement model matrices
- [x] Implement object transformations
- [ ] Camera movement and rotation
- [ ] Camera input handling

### Phase 3 — 3D Rendering

- [ ] Back-face culling
- [ ] Surface normals
- [ ] Basic lighting
- [ ] Material system
- [ ] Texture mapping
- [ ] Mesh loading
- [ ] Blender asset support

### Phase 4 — Engine Foundations

- [ ] Game loop architecture improvements
- [ ] Entity and component organization
- [ ] Input handling
- [ ] Asset loading
- [ ] Scene management
- [ ] Transform system

### Phase 5 — Gameplay Foundations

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

## Development Philosophy

- Build the engine from scratch rather than relying on an existing game engine.
- Understand the underlying concepts instead of blindly copying implementations.
- Keep the engine focused on the requirements of its intended game.
- Prioritize working features over unnecessary complexity.
- Develop incrementally and test every milestone.

## Goal

Create a playable 3D LAN multiplayer FPS using a custom Rust-based engine.

WARDEN is both a game-development experiment and a long-term learning project focused on graphics programming, systems programming, and multiplayer architecture.

---

## Screenshots

### 3D Cube Rendering

![WARDEN 3D Cube](docs/images/cube-render.png)

**Project:** WARDEN Engine  
**Language:** Rust  
**Graphics:** wgpu / WGSL  
**Status:** Early development
