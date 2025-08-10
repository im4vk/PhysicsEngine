//! Collision detection and response systems

use crate::vector::Vector2D;
use crate::particle::Particle;

/// Result of a collision detection check
#[derive(Debug, Clone)]
pub struct CollisionInfo {
    pub normal: Vector2D,
    pub penetration: f32,
    pub point: Vector2D,
}

/// Check collision between two circles
pub fn circle_circle_collision(p1: &Particle, p2: &Particle) -> Option<CollisionInfo> {
    let delta = p2.position - p1.position;
    let distance = delta.magnitude();
    let radius_sum = p1.radius + p2.radius;
    
    if distance < radius_sum {
        let penetration = radius_sum - distance;
        let normal = if distance > crate::constants::EPSILON {
            delta / distance
        } else {
            Vector2D::new(1.0, 0.0) // Default normal if particles are at same position
        };
        
        let point = p1.position + normal * p1.radius;
        
        Some(CollisionInfo {
            normal,
            penetration,
            point,
        })
    } else {
        None
    }
}

/// Resolve collision between two particles
pub fn resolve_collision(p1: &mut Particle, p2: &mut Particle, collision: &CollisionInfo) {
    // Separate particles
    let separation = collision.normal * (collision.penetration * 0.5);
    
    if !p1.is_static && !p2.is_static {
        p1.position -= separation;
        p2.position += separation;
    } else if !p1.is_static {
        p1.position -= separation * 2.0;
    } else if !p2.is_static {
        p2.position += separation * 2.0;
    }
    
    // Calculate relative velocity
    let relative_velocity = p2.velocity - p1.velocity;
    let velocity_along_normal = relative_velocity.dot(&collision.normal);
    
    // Don't resolve if objects are separating
    if velocity_along_normal > 0.0 {
        return;
    }
    
    // Calculate restitution
    let restitution = (p1.restitution + p2.restitution) * 0.5;
    
    // Calculate impulse magnitude
    let impulse_magnitude = -(1.0 + restitution) * velocity_along_normal;
    let impulse_magnitude = if p1.is_static && p2.is_static {
        0.0
    } else if p1.is_static {
        impulse_magnitude / p2.mass
    } else if p2.is_static {
        impulse_magnitude / p1.mass
    } else {
        impulse_magnitude / (1.0 / p1.mass + 1.0 / p2.mass)
    };
    
    // Apply impulse
    let impulse = collision.normal * impulse_magnitude;
    
    if !p1.is_static {
        p1.velocity -= impulse / p1.mass;
    }
    if !p2.is_static {
        p2.velocity += impulse / p2.mass;
    }
}