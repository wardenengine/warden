# WARDEN Engine

An experimental game engine written from scratch in **Rust** using **wgpu**.

WARDEN is a custom game engine focused on graphics programming, rendering, engine architecture, and systems programming. Its initial goal is to provide the foundation for **MP ShootDown**, a 3D LAN multiplayer first-person shooter.

## Status

**Early development — v0.1.0-alpha.2**

WARDEN has a working 3D rendering foundation, reusable mesh abstraction, and an initial game loop with delta-time updates.

### Implemented features

- [x] Window creation using `winit`
- [x] GPU initialization using `wgpu`
- [x] Surface configuration and resizing
- [x] Render loop and WGSL shader loading
- [x] Render pipeline creation
- [x] Vertex buffers and vertex attributes
- [x] Index buffers and indexed drawing
- [x] Basic 3D cube geometry
- [x] Depth buffering and depth testing
- [x] Right-handed 3D coordinate system (Y-up, -Z forward)
- [x] Camera view and perspective projection matrices
- [x] Camera uniform buffer and bind group
- [x] Camera projection updates when resizing the window
- [x] Model matrices generated in Rust using `glam`
- [x] Model uniform buffer and GPU bind group
- [x] Reusable object transformations for position, rotation, and scale
- [x] Procedural primitive generation
- [x] Reusable `Mesh` abstraction with vertex and index buffers
- [x] Mesh creation and submission through the graphics layer
- [x] Delta-time calculation
- [x] Basic game state and update loop

### Current development focus

**ECS foundations**

The next major step is separating game objects, their data, and the logic that operates on them.

Planned work:

- [ ] Entity IDs and component storage
- [ ] World structure for managing entities
- [ ] Adding, removing, and retrieving components
- [ ] Basic systems and component queries
- [ ] Connecting rendering to entity transforms

## Engine demonstration

### Rotating 3D cube

A demonstration of WARDEN's current rendering pipeline, showing a 3D cube rotating through model transformations calculated in Rust.

[![WARDEN Engine — 3D cube rendering](docs/images/cube-render.png)](docs/videos/Recording_2026-12-20-230245.mp4)

**[▶ Watch the rotating cube demonstration](docs/videos/Recording_2026-12-20-230245.mp4)**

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

### Development commands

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
├── docs/
│   ├── images/
│   │   └── cube-render.png
│   └── videos/
│       └── Recording_2026-12-20-230245.mp4
├── src/
│   ├── engine/
│   │   ├── mod.rs
│   │   └── time.rs
│   ├── graphics/
│   │   ├── shaders/
│   │   │   └── triangle.wgsl
│   │   ├── gfx.rs
│   │   ├── mesh.rs
│   │   ├── mod.rs
│   │   ├── texture.rs
│   │   └── vertex.rs
│   ├── math/
│   │   ├── mod.rs
│   │   └── transform.rs
│   ├── physics/
│   │   └── mod.rs
│   ├── scene/
│   │   ├── camera.rs
│   │   ├── entity.rs
│   │   └── mod.rs
│   ├── app.rs
│   ├── game.rs
│   └── main.rs
├── AUTHORS.md
├── Cargo.lock
├── Cargo.toml
├── index.html
├── LICENSE
├── README.md
├── robots.txt
├── SECURITY.md
└── sitemap.xml
```

The project is organized into separate modules for engine functionality, graphics, mathematics, physics, and scene management. The structure will evolve as development progresses.

## Development Roadmap

### Phase 1 — Graphics foundation

- [x] Initialize wgpu
- [x] Create and configure a rendering surface
- [x] Implement the render loop
- [x] Load WGSL shaders
- [x] Create a render pipeline
- [x] Render a triangle
- [x] Implement vertex buffers
- [x] Implement index buffers
- [x] Render basic 3D geometry
- [x] Implement depth buffering
- [x] Create reusable mesh and primitive abstractions

### Phase 2 — Camera and transformations

- [x] Establish a 3D coordinate system
- [x] Implement camera view matrix
- [x] Implement perspective projection
- [x] Integrate camera uniforms with the GPU
- [x] Implement model matrices
- [x] Implement object transformations
- [x] Implement basic delta-time updates
- [ ] Camera movement and rotation
- [ ] Camera input handling

### Phase 3 — 3D rendering

- [ ] Back-face culling
- [ ] Surface normals
- [ ] Basic lighting
- [ ] Material system
- [ ] Texture mapping
- [ ] Mesh loading
- [ ] Blender asset support

### Phase 4 — Engine foundations

- [x] Initial game loop abstraction
- [x] Basic game state and update handling
- [ ] Entity IDs and component storage
- [ ] World structure for entity management
- [ ] Basic systems and component queries
- [ ] Input handling
- [ ] Asset loading
- [ ] Scene management
- [ ] Transform system integration

### Phase 5 — Gameplay foundations

- [ ] Player controller
- [ ] FPS camera
- [ ] Collision detection
- [ ] Physics foundations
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

Create **MP ShootDown**, a playable 3D LAN multiplayer first-person shooter powered by WARDEN.

WARDEN is both a game-development experiment and a long-term project focused on graphics programming, systems programming, rendering architecture, and multiplayer technology.

## License

WARDEN is open source. See the [LICENSE](LICENSE) file for licensing details.

---

**Project:** WARDEN Engine  
**Language:** Rust  
**Graphics:** wgpu / WGSL  
**Status:** Early development  
**Repository:** [wardenengine/warden](https://github.com/wardenengine/warden)
