use pixels::{Pixels, SurfaceTexture};
use std::collections::HashMap;
use std::f64;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};
mod particle;
mod physics;
mod pool;
mod simulation;
use std::time::Instant;

use crate::particle::Particle;
use crate::physics::{distance_between_points, gradient_of_spiky_kernel, poly6_smoothing_kernel};

const SIMULATION_RATE: f64 = 60.0;
const SIMULATION_DT: f64 = 1.0 / SIMULATION_RATE;
const RADIUS: u32 = 3;
const SPACING: u32 = 1;
const GRID_WIDTH: u32 = 70;
const GRID_HEIGHT: u32 = 70;

const PIXELS_PER_METER: f64 = 20.0;

const WINDOW_WIDTH: u32 = 700;
const WINDOW_HEIGHT: u32 = 700;

const SMOOTHING_RADIUS_H: f64 = 5.0;
const GAS_CONSTANT_K: f64 = 10.0;
const REST_DENSITY: f64 = 0.3;

struct App {
    window: Option<Arc<Window>>,
    pixels: Option<Pixels<'static>>,
    particles: Vec<particle::Particle>,
    pool: pool::Pool,
    width: u32,
    height: u32,
    accumulator: f64,
    last_update: Instant,
}
impl Default for App {
    fn default() -> Self {
        Self {
            window: None,
            pixels: None,
            particles: Vec::new(),
            pool: pool::Pool::new(
                GRID_WIDTH,
                GRID_HEIGHT,
                RADIUS,
                SPACING,
                (WINDOW_WIDTH, WINDOW_HEIGHT),
            ),
            width: WINDOW_WIDTH,
            height: WINDOW_HEIGHT,
            accumulator: 0.0,
            last_update: Instant::now(),
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window_attrs = Window::default_attributes()
            .with_title("Fluid Simulation")
            .with_inner_size(winit::dpi::LogicalSize::new(self.width, self.height));

        let window = Arc::new(event_loop.create_window(window_attrs).unwrap());

        // SurfaceTexture needs to own a reference to the window.
        // Arc::clone(&window) creates a new Arc that points to the same window.
        let surface_texture = SurfaceTexture::new(self.width, self.height, Arc::clone(&window));

        // Pixels::new will return a Pixels<'static> because surface_texture owns the Arc.
        let pixels = Pixels::new(self.width, self.height, surface_texture).unwrap();

        self.window = Some(window);
        self.pixels = Some(pixels);
        self.pool.generate_grid();

        for (id, coord) in self.pool.grid.iter().enumerate() {
            self.particles
                .push(particle::Particle::new(id, self.pool.radius, *coord));
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }

            WindowEvent::Resized(new_size) => {
                self.width = new_size.width;
                self.height = new_size.height;

                self.pool.update_window((new_size.width, new_size.height));

                if let Some(pixels) = &mut self.pixels {
                    let _ = pixels.resize_surface(new_size.width, new_size.height);
                    let _ = pixels.resize_buffer(new_size.width, new_size.height);
                }

                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }

            WindowEvent::RedrawRequested => {
                if let Some(pixels) = &mut self.pixels {
                    let now = Instant::now();
                    let frame_time = now.duration_since(self.last_update).as_secs_f64();
                    self.last_update = now;
                    self.accumulator += frame_time;

                    // Render once per frame
                    let frame = pixels.frame_mut();
                    frame.fill(0);

                    // Cap accumulator to prevent spiral of death
                    if self.accumulator > 0.2 {
                        self.accumulator = 0.2;
                    }

                    // Update physics
                    while self.accumulator >= SIMULATION_DT {
                        self.accumulator -= SIMULATION_DT;

                        let mut spatial_hash: HashMap<(i32, i32), Vec<Particle>> = HashMap::new();
                        let hash_cell_size = ((RADIUS * 2 + SPACING * 2) * 4) as f64;
                        for particle in &self.particles {
                            let cell = (
                                (particle.position.x / hash_cell_size).floor() as i32,
                                (particle.position.y / hash_cell_size).floor() as i32,
                            );

                            spatial_hash
                                .entry(cell)
                                .or_insert_with(Vec::new)
                                .push(*particle);
                        }

                        // calxulate density and pressure of each particle
                        for i in 0..self.particles.len() {
                            let particle_i = &self.particles[i];
                            let mut density_i = 0.0;
                            let cell = (
                                (particle_i.position.x / hash_cell_size).floor() as i32,
                                (particle_i.position.y / hash_cell_size).floor() as i32,
                            );

                            let neighbors =
                                particle_i.find_neighbors(&spatial_hash, hash_cell_size);

                            for particle_j in neighbors {
                                let r = distance_between_points(
                                    particle_i.position,
                                    particle_j.position,
                                );

                                let smoothing_kernel = poly6_smoothing_kernel(
                                    r / PIXELS_PER_METER,
                                    SMOOTHING_RADIUS_H,
                                );

                                density_i += particle_j.mass * smoothing_kernel;
                            }

                            let pressure_i = GAS_CONSTANT_K * (density_i - REST_DENSITY);

                            let particle = &mut self.particles[i];

                            if let Some(items) = spatial_hash.get_mut(&cell) {
                                for item in items {
                                    if item.id == particle.id {
                                        item.density = density_i;
                                        item.pressure = pressure_i;

                                        break;
                                    }
                                }
                            }
                            particle.density = density_i;
                            particle.pressure = pressure_i;
                        }

                        // calculate force pressure
                        for i in 0..self.particles.len() {
                            let mut f_pressure = (0.0, 0.0);
                            let particle_i = &self.particles[i];
                            let neighbors =
                                particle_i.find_neighbors(&spatial_hash, hash_cell_size);

                            for particle_j in neighbors {
                                let distance = distance_between_points(
                                    particle_i.position,
                                    particle_j.position,
                                );

                                if distance / PIXELS_PER_METER < SMOOTHING_RADIUS_H {
                                    let gradient = gradient_of_spiky_kernel(
                                        particle_i.position,
                                        particle_j.position,
                                        SMOOTHING_RADIUS_H,
                                        distance / PIXELS_PER_METER,
                                    );

                                    // SPH Pressure Force Formula
                                    let term = particle_j.mass
                                        * (particle_i.pressure + particle_j.pressure)
                                        / (2.0 * particle_j.density);

                                    f_pressure.0 += term * gradient.0;
                                    f_pressure.1 += term * gradient.1;
                                }
                            }

                            // SPH formula has a negative sign: F = -Sum(...)
                            let particle_i = &mut self.particles[i];
                            particle_i.force = particle::Vec2 {
                                x: -f_pressure.0,
                                y: -f_pressure.1,
                            };
                        }

                        for i in 0..self.particles.len() {
                            let particle = &mut self.particles[i];

                            particle.update(SIMULATION_DT, (self.width, self.height));
                        }
                    }

                    for particle in &mut self.particles {
                        particle.draw(frame, (self.width, self.height));
                    }

                    if let Err(err) = pixels.render() {
                        eprintln!("pixels.render() failed: {err}");
                        event_loop.exit();
                    }
                }
                if let Some(window) = &mut self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::default();
    event_loop.run_app(&mut app).unwrap();
}
