use std::collections::HashMap;

const GRAVITY: f64 = 400.0;
const COLLISION_DAMPING: f64 = 0.9;
const VELOCITY: f64 = 0.0;
const MASS: f64 = 1.0;

#[derive(Copy, Clone)]
pub struct Particle {
    pub radius: u32,
    pub color: [u8; 4],
    pub velocity: Vec2,
    pub position: Vec2,
    pub force: Vec2,
    pub mass: f64,
    pub density: f64,
    pub pressure: f64,
    pub id: usize,
}

#[derive(Copy, Clone, Debug)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Particle {
    pub fn new(id: usize, radius: u32, position: Vec2) -> Self {
        Self {
            radius,
            color: [0, 119, 190, 255],
            velocity: Vec2 {
                x: VELOCITY,
                y: VELOCITY,
            },
            position,
            mass: MASS,
            pressure: 0.0,
            density: 0.0,
            force: Vec2 { x: 0.0, y: 0.0 },
            id,
        }
    }

    fn check_collision(&mut self, window: (u32, u32)) {
        let radius = self.radius as f64;
        let window_width = window.0 as f64;
        let window_height = window.1 as f64;

        // Check horizontal boundaries
        if self.position.x >= window_width - radius {
            self.position.x = window_width - radius; // Correct position
            self.velocity.x = -self.velocity.x * COLLISION_DAMPING;
        } else if self.position.x <= radius {
            self.position.x = radius;
            self.velocity.x = -self.velocity.x * COLLISION_DAMPING;
        }

        // Check vertical boundaries
        if self.position.y >= window_height - radius {
            self.position.y = window_height - radius;
            self.velocity.y = -self.velocity.y * COLLISION_DAMPING;
        } else if self.position.y <= radius {
            self.position.y = radius;
            self.velocity.y = -self.velocity.y * COLLISION_DAMPING;
        }
    }

    pub fn update(&mut self, dt: f64, window: (u32, u32)) {
        self.check_collision(window);
        let acceleration = (self.force.x / self.mass, self.force.y / self.mass);
        self.velocity.x += acceleration.0 * dt;
        self.velocity.y += acceleration.1 * dt + GRAVITY * dt;

        self.position.x += self.velocity.x * dt;
        self.position.y += self.velocity.y * dt;
    }

    pub fn draw(&self, frame: &mut [u8], window: (u32, u32)) {
        let mut x = self.radius;
        let mut y: u32 = 0;
        let cx = self.position.x as i32;
        let cy = self.position.y as i32;
        let mut err = 1 - x as i32;

        while x >= y {
            draw_filled_circle_scanline(cx, cy, x as i32, y as i32, self.color, frame, window);

            y += 1;
            if err < 0 {
                err += 2 * (y as i32) + 1;
            } else {
                x -= 1;
                err += 2 * (y as i32 - x as i32) + 1;
            }
        }
    }

    pub fn find_neighbors<'a>(
        &'a self,
        grid: &'a HashMap<(i32, i32), Vec<Particle>>,
        cell_size: f64,
    ) -> Vec<&'a Particle> {
        let cell_x = (self.position.x / cell_size) as i32;
        let cell_y = (self.position.y / cell_size) as i32;

        if let Some(cell_particles) = grid.get(&(cell_x, cell_y)) {
            cell_particles
                .iter()
                .filter(|other| !std::ptr::eq(*other, self))
                .collect()
        } else {
            Vec::new()
        }
    }
}

fn draw_filled_circle_scanline(
    cx: i32,
    cy: i32,
    x: i32,
    y: i32,
    color: [u8; 4],
    frame: &mut [u8],
    window: (u32, u32),
) {
    let width = window.0 as i32;
    let height = window.1 as i32;

    // Draw horizontal lines for each octant pair
    draw_scanline(cx - x, cx + x, cy + y, color, frame, width, height);
    draw_scanline(cx - x, cx + x, cy - y, color, frame, width, height);
    draw_scanline(cx - y, cx + y, cy + x, color, frame, width, height);
    draw_scanline(cx - y, cx + y, cy - x, color, frame, width, height);
}

fn draw_scanline(
    x_start: i32,
    x_end: i32,
    y: i32,
    color: [u8; 4],
    frame: &mut [u8],
    width: i32,
    height: i32,
) {
    // Bounds check for y
    if y < 0 || y >= height {
        return;
    }

    // Clamp x coordinates to screen bounds
    let x_start_clamped = x_start.max(0);
    let x_end_clamped = x_end.min(width - 1);

    // Early exit if range is invalid
    if x_start_clamped > x_end_clamped {
        return;
    }

    // Calculate row start in the frame buffer
    let y_offset = (y * width) as usize * 4;

    // Draw each pixel in the scanline
    for x in x_start_clamped..=x_end_clamped {
        let pixel_index = y_offset + (x as usize * 4);

        // Bounds check for frame buffer
        if pixel_index + 3 < frame.len() {
            frame[pixel_index..pixel_index + 4].copy_from_slice(&color);
        }
    }
}
