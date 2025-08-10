# Simple Physics Engine

A 2D physics engine built from scratch in Rust, featuring real-time simulation and visualization.

## Features

- ✅ **Vector Mathematics** - Complete 2D vector operations with arithmetic traits
- ✅ **Particle System** - Dynamic particles with mass, velocity, acceleration
- ✅ **Force System** - Gravity, drag, and extensible force framework
- ✅ **Collision Detection** - Circle-circle collision detection
- ✅ **Collision Response** - Realistic bouncing and momentum conservation
- ✅ **Multiple Integration Methods** - Euler, Semi-implicit Euler, Verlet, RK4
- ✅ **Physics World** - Complete simulation environment with boundaries
- ✅ **Real-time Rendering** - Visual feedback using macroquad

## Quick Start

### Prerequisites
- Rust 1.70 or later
- Cargo

### Building and Running

```bash
# Build the project
cargo build

# Run the demo
cargo run --bin demo

# Run tests
cargo test
```

## Architecture

```
src/
├── lib.rs          # Main library exports
├── main.rs         # Demo application
├── vector.rs       # 2D vector mathematics
├── particle.rs     # Particle/rigid body system
├── forces.rs       # Force implementations (gravity, drag, etc.)
├── collision.rs    # Collision detection and response
├── integration.rs  # Numerical integration methods
└── world.rs        # Physics world management
```

## Usage Example

```rust
use simple_physics_engine::{PhysicsWorld, Particle, Vector2D};
use simple_physics_engine::forces::Gravity;

// Create a physics world
let mut world = PhysicsWorld::new();

// Add gravity
world.add_force(Box::new(Gravity::earth()));

// Create a particle
let particle = Particle::new(
    Vector2D::new(100.0, 50.0),  // position
    1.0,                         // mass
    10.0                         // radius
);
world.add_particle(particle);

// Run simulation
loop {
    world.update(1.0/60.0);  // 60 FPS
    world.render();
}
```

## Integration Methods

The engine supports multiple numerical integration methods:

- **Euler**: Simple but less stable
- **Semi-implicit Euler**: Good balance of simplicity and stability (default)
- **Verlet**: More stable, ideal for physics simulations
- **RK4**: Most accurate but computationally expensive

## Dependencies

- `nalgebra`: Advanced linear algebra (future enhancement)
- `macroquad`: Simple 2D rendering and window management
- `rand`: Random number generation for demos

## License

MIT License - see LICENSE file for details.