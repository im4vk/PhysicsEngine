//! Vector mathematics for 2D physics calculations

use std::ops::{Add, Sub, Mul, Div, AddAssign, SubAssign, MulAssign, DivAssign};

/// A 2D vector for position, velocity, acceleration, and force calculations
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector2D {
    pub x: f32,
    pub y: f32,
}

impl Vector2D {
    /// Create a new vector with given x and y components
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    
    /// Create a zero vector
    pub fn zero() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
    
    /// Create a unit vector pointing right
    pub fn unit_x() -> Self {
        Self { x: 1.0, y: 0.0 }
    }
    
    /// Create a unit vector pointing up
    pub fn unit_y() -> Self {
        Self { x: 0.0, y: 1.0 }
    }
    
    /// Calculate the magnitude (length) of the vector
    pub fn magnitude(&self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    
    /// Calculate the squared magnitude (avoids sqrt for performance)
    pub fn magnitude_squared(&self) -> f32 {
        self.x * self.x + self.y * self.y
    }
    
    /// Normalize the vector to unit length
    pub fn normalize(&self) -> Self {
        let mag = self.magnitude();
        if mag > crate::constants::EPSILON {
            Self {
                x: self.x / mag,
                y: self.y / mag,
            }
        } else {
            *self
        }
    }
    
    /// Normalize the vector in place
    pub fn normalize_mut(&mut self) {
        *self = self.normalize();
    }
    
    /// Calculate dot product with another vector
    pub fn dot(&self, other: &Vector2D) -> f32 {
        self.x * other.x + self.y * other.y
    }
    
    /// Calculate cross product (returns scalar in 2D)
    pub fn cross(&self, other: &Vector2D) -> f32 {
        self.x * other.y - self.y * other.x
    }
    
    /// Calculate distance to another vector
    pub fn distance_to(&self, other: &Vector2D) -> f32 {
        (*self - *other).magnitude()
    }
    
    /// Calculate squared distance to another vector
    pub fn distance_squared_to(&self, other: &Vector2D) -> f32 {
        (*self - *other).magnitude_squared()
    }
    
    /// Rotate vector by angle (in radians)
    pub fn rotate(&self, angle: f32) -> Self {
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        Self {
            x: self.x * cos_a - self.y * sin_a,
            y: self.x * sin_a + self.y * cos_a,
        }
    }
    
    /// Get the angle of this vector in radians
    pub fn angle(&self) -> f32 {
        self.y.atan2(self.x)
    }
    
    /// Linear interpolation between two vectors
    pub fn lerp(&self, other: &Vector2D, t: f32) -> Self {
        *self + (*other - *self) * t
    }
}

// Implement arithmetic operations
impl Add for Vector2D {
    type Output = Vector2D;
    
    fn add(self, other: Vector2D) -> Vector2D {
        Vector2D {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Vector2D {
    type Output = Vector2D;
    
    fn sub(self, other: Vector2D) -> Vector2D {
        Vector2D {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Mul<f32> for Vector2D {
    type Output = Vector2D;
    
    fn mul(self, scalar: f32) -> Vector2D {
        Vector2D {
            x: self.x * scalar,
            y: self.y * scalar,
        }
    }
}

impl Mul<Vector2D> for f32 {
    type Output = Vector2D;
    
    fn mul(self, vector: Vector2D) -> Vector2D {
        Vector2D {
            x: self * vector.x,
            y: self * vector.y,
        }
    }
}

impl Div<f32> for Vector2D {
    type Output = Vector2D;
    
    fn div(self, scalar: f32) -> Vector2D {
        Vector2D {
            x: self.x / scalar,
            y: self.y / scalar,
        }
    }
}

// Implement assignment operations
impl AddAssign for Vector2D {
    fn add_assign(&mut self, other: Vector2D) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl SubAssign for Vector2D {
    fn sub_assign(&mut self, other: Vector2D) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

impl MulAssign<f32> for Vector2D {
    fn mul_assign(&mut self, scalar: f32) {
        self.x *= scalar;
        self.y *= scalar;
    }
}

impl DivAssign<f32> for Vector2D {
    fn div_assign(&mut self, scalar: f32) {
        self.x /= scalar;
        self.y /= scalar;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_vector_creation() {
        let v = Vector2D::new(3.0, 4.0);
        assert_eq!(v.x, 3.0);
        assert_eq!(v.y, 4.0);
    }
    
    #[test]
    fn test_magnitude() {
        let v = Vector2D::new(3.0, 4.0);
        assert_eq!(v.magnitude(), 5.0);
    }
    
    #[test]
    fn test_normalize() {
        let v = Vector2D::new(3.0, 4.0);
        let normalized = v.normalize();
        assert!((normalized.magnitude() - 1.0).abs() < crate::constants::EPSILON);
    }
    
    #[test]
    fn test_dot_product() {
        let v1 = Vector2D::new(1.0, 2.0);
        let v2 = Vector2D::new(3.0, 4.0);
        assert_eq!(v1.dot(&v2), 11.0);
    }
    
    #[test]
    fn test_arithmetic() {
        let v1 = Vector2D::new(1.0, 2.0);
        let v2 = Vector2D::new(3.0, 4.0);
        
        let sum = v1 + v2;
        assert_eq!(sum, Vector2D::new(4.0, 6.0));
        
        let diff = v2 - v1;
        assert_eq!(diff, Vector2D::new(2.0, 2.0));
        
        let scaled = v1 * 2.0;
        assert_eq!(scaled, Vector2D::new(2.0, 4.0));
    }
}