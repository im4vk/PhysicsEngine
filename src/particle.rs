//! Particle and rigid body implementations

use crate::vector::Vector2D;

/// A particle in the physics simulation
#[derive(Debug, Clone)]
pub struct Particle {
    /// Current position
    pub position: Vector2D,
    /// Current velocity
    pub velocity: Vector2D,
    /// Current acceleration
    pub acceleration: Vector2D,
    /// Mass of the particle
    pub mass: f32,
    /// Radius for collision detection
    pub radius: f32,
    /// Coefficient of restitution (bounciness)
    pub restitution: f32,
    /// Whether the particle is static (immovable)
    pub is_static: bool,
}

impl Particle {
    /// Create a new particle with given properties
    pub fn new(position: Vector2D, mass: f32, radius: f32) -> Self {
        Self {
            position,
            velocity: Vector2D::zero(),
            acceleration: Vector2D::zero(),
            mass,
            radius,
            restitution: 0.8,
            is_static: false,
        }
    }
    
    /// Create a static particle (immovable)
    pub fn new_static(position: Vector2D, radius: f32) -> Self {
        Self {
            position,
            velocity: Vector2D::zero(),
            acceleration: Vector2D::zero(),
            mass: f32::INFINITY,
            radius,
            restitution: 0.8,
            is_static: true,
        }
    }
    
    /// Apply a force to the particle
    pub fn apply_force(&mut self, force: Vector2D) {
        if !self.is_static && self.mass > 0.0 {
            self.acceleration += force / self.mass;
        }
    }
    
    /// Update particle physics (called each frame)
    pub fn update(&mut self, dt: f32) {
        if !self.is_static {
            // Integrate velocity and position
            self.velocity += self.acceleration * dt;
            self.position += self.velocity * dt;
            
            // Reset acceleration for next frame
            self.acceleration = Vector2D::zero();
        }
    }
    
    /// Get kinetic energy of the particle
    pub fn kinetic_energy(&self) -> f32 {
        if self.is_static {
            0.0
        } else {
            0.5 * self.mass * self.velocity.magnitude_squared()
        }
    }
    
    /// Get momentum of the particle
    pub fn momentum(&self) -> Vector2D {
        if self.is_static {
            Vector2D::zero()
        } else {
            self.velocity * self.mass
        }
    }
}