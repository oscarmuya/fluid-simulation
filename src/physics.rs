use crate::particle::Vec2;
use std::f64;

/// Computes the poly6 smoothing kernel value.
///
/// Formula: W(r, h) = (315 / (64 * pi * h^9)) * (h^2 - r^2)^3  if r < h
///          W(r, h) = 0  if r >= h
///
/// # Arguments
/// * `r` - Distance between two particles
/// * `h` - Smoothing radius (how far we look for neighbors)
///
/// # Returns
/// Kernel weight value indicating neighbor influence
pub fn poly6_smoothing_kernel(r: f64, h: f64) -> f64 {
    if r >= h {
        return 0.0;
    }
    let temp = h * h - r * r;
    let factor = 315.0 / (64.0 * f64::consts::PI * h.powf(9.0));
    factor * temp * temp * temp
}

/// Calculates the Euclidean distance between two points.
///
/// Formula: distance = sqrt((a.x - b.x)^2 + (a.y - b.y)^2)
///
/// # Arguments
/// * `a` - First point position
/// * `b` - Second point position
///
/// # Returns
/// Euclidean distance between points a and b
pub fn distance_between_points(a: Vec2, b: Vec2) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    f64::hypot(dx, dy)
}

/// Computes the gradient of the spiky kernel between two points.
//
/// # Arguments
/// * `a` - First particle position
/// * `b` - Second particle position
/// * `h` - Smoothing radius
/// * `distance` - Pre-computed distance between a and b
///
/// # Returns
/// Tuple (grad_x, grad_y) representing the gradient vector
pub fn gradient_of_spiky_kernel(a: Vec2, b: Vec2, h: f64, distance: f64) -> (f64, f64) {
    if distance >= h || distance <= 0.00001 {
        return (0.0, 0.0);
    }
    let r_ij = (a.x - b.x, a.y - b.y);
    let direction = (r_ij.0 / distance, r_ij.1 / distance);
    let slope_magnitude = -45.0 / (f64::consts::PI * h.powf(6.0)) * (h - distance).powf(2.0);
    (direction.0 * slope_magnitude, direction.1 * slope_magnitude)
}
