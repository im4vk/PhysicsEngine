//! Numerical integration methods for physics simulation

use crate::vector::Vector2D;
use crate::particle::Particle;

/// Euler integration method (simple but less stable)
pub fn euler_integrate(particle: &mut Particle, dt: f32) {
    if !particle.is_static {
        particle.velocity += particle.acceleration * dt;
        particle.position += particle.velocity * dt;
    }
}

/// Verlet integration method (more stable, good for physics)
pub fn verlet_integrate(
    particle: &mut Particle,
    previous_position: Vector2D,
    dt: f32,
) -> Vector2D {
    if particle.is_static {
        return particle.position;
    }
    
    let new_position = particle.position * 2.0 - previous_position + particle.acceleration * dt * dt;
    let new_previous = particle.position;
    
    // Update velocity for convenience (not strictly necessary for Verlet)
    particle.velocity = (new_position - particle.position) / dt;
    particle.position = new_position;
    
    new_previous
}

/// Semi-implicit Euler (symplectic Euler) - good balance of simplicity and stability
pub fn semi_implicit_euler_integrate(particle: &mut Particle, dt: f32) {
    if !particle.is_static {
        particle.velocity += particle.acceleration * dt;
        particle.position += particle.velocity * dt;
    }
}

/// RK4 integration method (most accurate but computationally expensive)
pub fn rk4_integrate(particle: &mut Particle, dt: f32) {
    if particle.is_static {
        return;
    }
    
    let initial_pos = particle.position;
    let initial_vel = particle.velocity;
    let initial_acc = particle.acceleration;
    
    // k1
    let k1_vel = initial_vel;
    let k1_acc = initial_acc;
    
    // k2
    let k2_pos = initial_pos + k1_vel * (dt * 0.5);
    let k2_vel = initial_vel + k1_acc * (dt * 0.5);
    let k2_acc = initial_acc; // Assuming constant acceleration for simplicity
    
    // k3
    let k3_pos = initial_pos + k2_vel * (dt * 0.5);
    let k3_vel = initial_vel + k2_acc * (dt * 0.5);
    let k3_acc = initial_acc;
    
    // k4
    let k4_vel = initial_vel + k3_acc * dt;
    let k4_acc = initial_acc;
    
    // Final integration
    particle.position = initial_pos + (k1_vel + k2_vel * 2.0 + k3_vel * 2.0 + k4_vel) * (dt / 6.0);
    particle.velocity = initial_vel + (k1_acc + k2_acc * 2.0 + k3_acc * 2.0 + k4_acc) * (dt / 6.0);
}