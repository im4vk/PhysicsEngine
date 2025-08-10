use macroquad::prelude::*;
use simple_physics_engine::{PhysicsWorld, Vector2D, Particle};
use simple_physics_engine::forces::{Gravity, Drag};
use simple_physics_engine::world::IntegrationMethod;
use ::rand::{Rng, thread_rng};

#[macroquad::main("Simple Physics Engine Demo")]
async fn main() {
    println!("🚀 Starting Simple Physics Engine Demo");
    
    // Initialize physics world with screen size
    let mut world = PhysicsWorld::new();
    world.set_bounds(Vector2D::zero(), Vector2D::new(screen_width(), screen_height()));
    
    // Add forces
    world.add_force(Box::new(Gravity::new(Vector2D::new(0.0, 300.0)))); // Downward gravity
    world.add_force(Box::new(Drag::new(0.001))); // Light air resistance
    
    // Create demo scenarios
    let mut demo_mode = 0;
    let mut last_spawn_time = 0.0;
    
    // Initialize first demo
    setup_bouncing_balls(&mut world);
    
    loop {
        clear_background(Color::from_rgba(20, 20, 30, 255));
        
        // Handle input for different demos
        if is_key_pressed(KeyCode::Key1) {
            demo_mode = 0;
            world.clear();
            setup_bouncing_balls(&mut world);
        } else if is_key_pressed(KeyCode::Key2) {
            demo_mode = 1;
            world.clear();
            setup_particle_fountain(&mut world);
        } else if is_key_pressed(KeyCode::Key3) {
            demo_mode = 2;
            world.clear();
            setup_collision_demo(&mut world);
        }
        
        // Toggle integration methods
        if is_key_pressed(KeyCode::I) {
            world.integration_method = match world.integration_method {
                IntegrationMethod::SemiImplicitEuler => IntegrationMethod::Euler,
                IntegrationMethod::Euler => IntegrationMethod::Verlet,
                IntegrationMethod::Verlet => IntegrationMethod::RK4,
                IntegrationMethod::RK4 => IntegrationMethod::SemiImplicitEuler,
            };
            println!("Integration method: {:?}", world.integration_method);
        }
        
        // Add particles continuously for fountain demo
        if demo_mode == 1 {
            if get_time() - last_spawn_time > 0.1 {
                spawn_fountain_particle(&mut world);
                last_spawn_time = get_time();
            }
        }
        
        // Add particle on mouse click
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mouse_x, mouse_y) = mouse_position();
            let mut rng = thread_rng();
            let particle = Particle::new(
                Vector2D::new(mouse_x, mouse_y),
                rng.gen_range(0.5..2.0),
                rng.gen_range(5.0..15.0),
            );
            world.add_particle(particle);
        }
        
        // Update physics simulation
        world.update(get_frame_time());
        
        // Render world
        world.render();
        
        // Draw UI
        draw_ui(&world, demo_mode);
        
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        
        next_frame().await
    }
    
    println!("👋 Physics simulation ended");
}

fn setup_bouncing_balls(world: &mut PhysicsWorld) {
    let mut rng = thread_rng();
    
    // Create several bouncing balls with random properties
    for _ in 0..8 {
        let x = rng.gen_range(50.0..screen_width() - 50.0);
        let y = rng.gen_range(50.0..200.0);
        let mass = rng.gen_range(0.5..3.0);
        let radius = rng.gen_range(8.0..20.0);
        
        let mut particle = Particle::new(Vector2D::new(x, y), mass, radius);
        particle.velocity = Vector2D::new(
            rng.gen_range(-100.0..100.0),
            rng.gen_range(-50.0..50.0),
        );
        particle.restitution = rng.gen_range(0.6..0.9);
        
        world.add_particle(particle);
    }
}

fn setup_particle_fountain(world: &mut PhysicsWorld) {
    // Add a few static particles as obstacles
    let obstacles = [
        (200.0, 400.0, 30.0),
        (400.0, 350.0, 25.0),
        (600.0, 450.0, 35.0),
    ];
    
    for (x, y, radius) in obstacles {
        let obstacle = Particle::new_static(Vector2D::new(x, y), radius);
        world.add_particle(obstacle);
    }
}

fn spawn_fountain_particle(world: &mut PhysicsWorld) {
    let mut rng = thread_rng();
    
    let fountain_x = screen_width() * 0.5;
    let fountain_y = screen_height() - 50.0;
    
    let mut particle = Particle::new(
        Vector2D::new(fountain_x, fountain_y),
        rng.gen_range(0.3..0.8),
        rng.gen_range(3.0..8.0),
    );
    
    particle.velocity = Vector2D::new(
        rng.gen_range(-150.0..150.0),
        rng.gen_range(-400.0..-200.0),
    );
    particle.restitution = rng.gen_range(0.3..0.7);
    
    world.add_particle(particle);
    
    // Remove old particles to prevent infinite accumulation
    if world.particle_count() > 150 {
        world.particles.remove(0);
        world.previous_positions.remove(0);
    }
}

fn setup_collision_demo(world: &mut PhysicsWorld) {
    // Create a pendulum-like setup
    let center_x = screen_width() * 0.5;
    let center_y = screen_height() * 0.3;
    
    // Large central particle
    let mut center = Particle::new(Vector2D::new(center_x, center_y), 5.0, 25.0);
    center.velocity = Vector2D::zero();
    world.add_particle(center);
    
    // Smaller particles in a circle around it
    for i in 0..6 {
        let angle = (i as f32) * std::f32::consts::PI * 2.0 / 6.0;
        let radius = 80.0;
        let x = center_x + angle.cos() * radius;
        let y = center_y + angle.sin() * radius;
        
        let mut particle = Particle::new(Vector2D::new(x, y), 1.0, 12.0);
        particle.velocity = Vector2D::new(
            -angle.sin() * 50.0,
            angle.cos() * 50.0,
        );
        particle.restitution = 0.8;
        
        world.add_particle(particle);
    }
}

fn draw_ui(world: &PhysicsWorld, demo_mode: i32) {
    // Background for UI
    draw_rectangle(0.0, 0.0, 300.0, 150.0, Color::from_rgba(0, 0, 0, 128));
    
    // FPS and particle count
    draw_text(&format!("FPS: {}", get_fps()), 10.0, 25.0, 20.0, WHITE);
    draw_text(&format!("Particles: {}", world.particle_count()), 10.0, 45.0, 18.0, WHITE);
    draw_text(&format!("Energy: {:.1}", world.total_energy()), 10.0, 65.0, 18.0, WHITE);
    draw_text(&format!("Integration: {:?}", world.integration_method), 10.0, 85.0, 16.0, YELLOW);
    
    // Demo controls
    let demo_name = match demo_mode {
        0 => "Bouncing Balls",
        1 => "Particle Fountain", 
        2 => "Collision Demo",
        _ => "Unknown",
    };
    draw_text(&format!("Demo: {}", demo_name), 10.0, 110.0, 18.0, SKYBLUE);
    
    // Instructions
    draw_text("Controls:", 10.0, screen_height() - 120.0, 18.0, WHITE);
    draw_text("1,2,3 - Change demo", 10.0, screen_height() - 100.0, 16.0, GRAY);
    draw_text("I - Toggle integration", 10.0, screen_height() - 80.0, 16.0, GRAY);
    draw_text("Click - Add particle", 10.0, screen_height() - 60.0, 16.0, GRAY);
    draw_text("ESC - Exit", 10.0, screen_height() - 40.0, 16.0, GRAY);
}