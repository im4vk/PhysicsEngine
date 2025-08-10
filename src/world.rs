//! Physics world that manages all particles and forces

use crate::vector::Vector2D;
use crate::particle::Particle;
use crate::forces::Force;
use crate::collision;
use crate::integration;
use macroquad::prelude::*;

/// Main physics simulation world
pub struct PhysicsWorld {
    /// All particles in the simulation
    pub particles: Vec<Particle>,
    /// Forces applied to all particles
    pub forces: Vec<Box<dyn Force>>,
    /// Simulation timestep
    pub dt: f32,
    /// World boundaries
    pub bounds: (Vector2D, Vector2D), // (min, max)
    /// Previous positions for Verlet integration
    pub previous_positions: Vec<Vector2D>,
    /// Integration method to use
    pub integration_method: IntegrationMethod,
}

#[derive(Debug, Clone, Copy)]
pub enum IntegrationMethod {
    Euler,
    SemiImplicitEuler,
    Verlet,
    RK4,
}

impl PhysicsWorld {
    /// Create a new physics world
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            forces: Vec::new(),
            dt: 1.0 / 60.0, // 60 FPS
            bounds: (Vector2D::new(0.0, 0.0), Vector2D::new(800.0, 600.0)),
            previous_positions: Vec::new(),
            integration_method: IntegrationMethod::SemiImplicitEuler,
        }
    }
    
    /// Add a particle to the world
    pub fn add_particle(&mut self, particle: Particle) {
        self.previous_positions.push(particle.position);
        self.particles.push(particle);
    }
    
    /// Add a force that affects all particles
    pub fn add_force(&mut self, force: Box<dyn Force>) {
        self.forces.push(force);
    }
    
    /// Set world boundaries
    pub fn set_bounds(&mut self, min: Vector2D, max: Vector2D) {
        self.bounds = (min, max);
    }
    
    /// Update the physics simulation
    pub fn update(&mut self, dt: f32) {
        self.dt = dt;
        
        // Apply forces to all particles
        for force in &self.forces {
            for particle in &mut self.particles {
                force.apply(particle);
            }
        }
        
        // Integrate motion based on chosen method
        match self.integration_method {
            IntegrationMethod::Euler => {
                for particle in &mut self.particles {
                    integration::euler_integrate(particle, self.dt);
                }
            }
            IntegrationMethod::SemiImplicitEuler => {
                for particle in &mut self.particles {
                    integration::semi_implicit_euler_integrate(particle, self.dt);
                }
            }
            IntegrationMethod::Verlet => {
                for (i, particle) in self.particles.iter_mut().enumerate() {
                    let prev_pos = self.previous_positions[i];
                    self.previous_positions[i] = integration::verlet_integrate(
                        particle, prev_pos, self.dt
                    );
                }
            }
            IntegrationMethod::RK4 => {
                for particle in &mut self.particles {
                    integration::rk4_integrate(particle, self.dt);
                }
            }
        }
        
        // Handle boundary collisions
        self.handle_boundary_collisions();
        
        // Handle particle-particle collisions
        self.handle_particle_collisions();
        
        // Clear accelerations for next frame
        for particle in &mut self.particles {
            particle.acceleration = Vector2D::zero();
        }
    }
    
    /// Handle collisions with world boundaries
    fn handle_boundary_collisions(&mut self) {
        let (min_bounds, max_bounds) = self.bounds;
        
        for particle in &mut self.particles {
            if particle.is_static {
                continue;
            }
            
            // Left boundary
            if particle.position.x - particle.radius < min_bounds.x {
                particle.position.x = min_bounds.x + particle.radius;
                particle.velocity.x = -particle.velocity.x * particle.restitution;
            }
            
            // Right boundary
            if particle.position.x + particle.radius > max_bounds.x {
                particle.position.x = max_bounds.x - particle.radius;
                particle.velocity.x = -particle.velocity.x * particle.restitution;
            }
            
            // Top boundary
            if particle.position.y - particle.radius < min_bounds.y {
                particle.position.y = min_bounds.y + particle.radius;
                particle.velocity.y = -particle.velocity.y * particle.restitution;
            }
            
            // Bottom boundary
            if particle.position.y + particle.radius > max_bounds.y {
                particle.position.y = max_bounds.y - particle.radius;
                particle.velocity.y = -particle.velocity.y * particle.restitution;
            }
        }
    }
    
    /// Handle collisions between particles
    fn handle_particle_collisions(&mut self) {
        let particle_count = self.particles.len();
        
        for i in 0..particle_count {
            for j in (i + 1)..particle_count {
                if let Some(collision_info) = collision::circle_circle_collision(
                    &self.particles[i],
                    &self.particles[j],
                ) {
                    // We need to split the borrow to satisfy the borrow checker
                    let (left, right) = self.particles.split_at_mut(j);
                    collision::resolve_collision(&mut left[i], &mut right[0], &collision_info);
                }
            }
        }
    }
    
    /// Render the physics world using macroquad
    pub fn render(&self) {
        // Draw particles
        for particle in &self.particles {
            let color = if particle.is_static {
                GRAY
            } else {
                // Color based on speed for visual effect
                let speed = particle.velocity.magnitude();
                let intensity = (speed * 0.1).min(1.0);
                Color::from_rgba(
                    (255.0 * intensity) as u8,
                    (100.0 * (1.0 - intensity)) as u8,
                    255 - (255.0 * intensity) as u8,
                    255,
                )
            };
            
            draw_circle(
                particle.position.x,
                particle.position.y,
                particle.radius,
                color,
            );
            
            // Draw velocity vector for debugging
            if !particle.is_static && particle.velocity.magnitude() > 0.1 {
                let end_pos = particle.position + particle.velocity * 10.0;
                draw_line(
                    particle.position.x,
                    particle.position.y,
                    end_pos.x,
                    end_pos.y,
                    2.0,
                    WHITE,
                );
            }
        }
        
        // Draw world boundaries
        let (min_bounds, max_bounds) = self.bounds;
        draw_rectangle_lines(
            min_bounds.x,
            min_bounds.y,
            max_bounds.x - min_bounds.x,
            max_bounds.y - min_bounds.y,
            2.0,
            WHITE,
        );
    }
    
    /// Get total energy in the system
    pub fn total_energy(&self) -> f32 {
        self.particles.iter().map(|p| p.kinetic_energy()).sum()
    }
    
    /// Get number of particles
    pub fn particle_count(&self) -> usize {
        self.particles.len()
    }
    
    /// Clear all particles
    pub fn clear(&mut self) {
        self.particles.clear();
        self.previous_positions.clear();
    }
}