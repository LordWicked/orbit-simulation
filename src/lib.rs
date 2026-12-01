
#[cfg(feature = "single-precision")]
pub type Real = f32;

#[cfg(not(feature = "single-precision"))]
pub type Real = f64;

pub mod forward_euler;

pub const G: Real = 6.674_30e-11;

pub mod vector {
    use std::marker::PhantomData;
    use std::ops::{Add, Sub};

    pub use super::Real;
    #[derive(Debug, Clone, Copy, PartialEq, Default)]
    pub struct Pos;
    #[derive(Debug, Clone, Copy, PartialEq, Default)]
    pub struct Vel;
    #[derive(Debug, Clone, Copy, PartialEq, Default)]
    pub struct Acc;

    /// Implementing a Vector and related methods needed for the solvers.
    #[derive(Debug, Clone, Copy, PartialEq, Default)]
    pub struct Vector<T>{
        pub x: Real, 
        pub y: Real, 
        pub z: Real,
        _marker: PhantomData<T>,
    }

    impl<T> Vector<T>{
        pub fn new(x: Real, y: Real, z: Real) -> Self {
            Self { x, y, z, _marker: PhantomData }
        }

        pub fn mag_sq(&self) -> Real {
            self.x * self.x + self.y * self.y + self.z * self.z
        }

        pub fn mag(&self) -> Real {
            self.mag_sq().sqrt()
        }

        pub fn scalar_mul(&self, mul: Real) -> Vector<T>{
            Vector::new(
                self.x * mul,
                self.y * mul,
                self.z * mul,
            )
        }
    }

    
    impl Add<Vector<Pos>> for Vector<Pos> {
        type Output = Vector<Pos>;
        
        fn add(self, other: Vector<Pos>) -> Vector<Pos> {
            Vector::new(
                self.x + other.x,
                self.y + other.y,
                self.z + other.z,
            )
        }
    }
    
    impl Add<Vector<Vel>> for Vector<Vel> {
        type Output = Vector<Vel>;
        
        fn add(self, other: Vector<Vel>) -> Vector<Vel> {
            Vector::new(
                self.x + other.x,
                self.y + other.y,
                self.z + other.z,
            )
        }
    }
    
    impl Add<Vector<Acc>> for Vector<Acc> {
        type Output = Vector<Acc>;
        
        fn add(self, other: Vector<Acc>) -> Vector<Acc> {
            Vector::new(
                self.x + other.x,
                self.y + other.y,
                self.z + other.z,
            )
        }
    }
    

    impl Sub<Vector<Pos>> for Vector<Pos> {
        type Output = Vector<Pos>;
        
        fn sub(self, other: Vector<Pos>) -> Vector<Pos> {
            Vector::new(
                self.x - other.x,
                self.y - other.y,
                self.z - other.z,
            )
        }
    }
    
    impl Sub<Vector<Vel>> for Vector<Vel> {
        type Output = Vector<Vel>;
        
        fn sub(self, other: Vector<Vel>) -> Vector<Vel> {
            Vector::new(
                self.x - other.x,
                self.y - other.y,
                self.z - other.z,
            )
        }
    }
    
    impl Sub<Vector<Acc>> for Vector<Acc> {
        type Output = Vector<Acc>;
        
        fn sub(self, other: Vector<Acc>) -> Vector<Acc> {
            Vector::new(
                self.x - other.x,
                self.y - other.y,
                self.z - other.z,
            )
        }
    }

    impl Vector<Pos> {
        pub fn potential_energy(&self) -> Real{
            -1.0 / self.mag_sq().sqrt()
        }
    }
    
    impl Vector<Vel> {
        pub fn kinetic_energy(&self) -> Real{
            0.5 * self.mag_sq()
        } 
        
        pub fn to_pos(&self, mult: Real) -> Vector<Pos>{
            Vector::new(
                self.x * mult,
                self.y * mult,
                self.z * mult,
            )
        }
    }
    
    impl Vector<Acc> {
        pub fn new_acceleration(distance: &Vector<Pos>) -> Self {
            let r_2 = distance.mag_sq();
            let mag = r_2.sqrt();
            Self {
                x: -distance.x / (r_2 * mag),
                y: -distance.y / (r_2 * mag),
                z: -distance.z / (r_2 * mag),
                _marker: PhantomData,
            }
        }
        
        pub fn to_vel(&self, mult: Real) -> Vector<Vel>{
            Vector::new(
                self.x * mult,
                self.y * mult,
                self.z * mult,
            )
        }
    }
}