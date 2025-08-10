//! Force implementations for the physics engine

use crate::vector::Vector2D;
use crate::particle::Particle;

/// Trait for forces that can be applied to particles
pub trait Force {
    fn apply(&self, particle: &mut Particle);
}

/// Constant gravity force
#[derive(Debug, Clone)]
pub struct Gravity {
    pub acceleration: Vector2D,
}

impl Gravity {
    pub fn new(acceleration: Vector2D) -> Self {
        Self { acceleration }
    }
    
    pub fn earth() -> Self {
        Self {
            acceleration: Vector2D::new(0.0, crate::constants::GRAVITY),
        }
    }
}

impl Force for Gravity {
    fn apply(&self, particle: &mut Particle) {
        if !particle.is_static {
            let force = self.acceleration * particle.mass;
            particle.apply_force(force);
        }
    }
}

/// Air resistance/drag force
#[derive(Debug, Clone)]
pub struct Drag {
    pub coefficient: f32,
}

impl Drag {
    pub fn new(coefficient: f32) -> Self {
        Self { coefficient }
    }
}

impl Force for Drag {
    fn apply(&self, particle: &mut Particle) {
        if !particle.is_static {
            let speed = particle.velocity.magnitude();
            if speed > crate::constants::EPSILON {
                let drag_force = particle.velocity.normalize() * 
                    (-self.coefficient * speed * speed);
                particle.apply_force(drag_force);
            }
        }
    }
}