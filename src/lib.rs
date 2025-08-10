//! # Simple Physics Engine
//! 
//! A 2D physics engine built from scratch in Rust, featuring:
//! - Vector mathematics and operations
//! - Particle and rigid body dynamics
//! - Various force implementations (gravity, springs, friction)
//! - Collision detection and response
//! - Numerical integration methods
//! - Real-time visualization

pub mod vector;
pub mod particle;
pub mod forces;
pub mod collision;
pub mod integration;
pub mod world;

// Re-export main types for convenience
pub use vector::Vector2D;
pub use particle::Particle;
pub use world::PhysicsWorld;

/// Common physics constants
pub mod constants {
    /// Standard gravity acceleration (m/s²)
    pub const GRAVITY: f32 = 9.81;
    
    /// Default air density for drag calculations
    pub const AIR_DENSITY: f32 = 1.225;
    
    /// Small epsilon value for floating point comparisons
    pub const EPSILON: f32 = 1e-6;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        // Basic smoke test
        let _world = PhysicsWorld::new();
        assert!(true);
    }
}