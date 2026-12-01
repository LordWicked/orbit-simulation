use std::marker::PhantomData;
use std::ops::{Add, Div, Mul, Sub};

pub use super::Real;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
/// Vector type to specify specific functionality relating position, like potential_energy()
/// 
/// Warning: Used for points and displacement. Programmers discretion is advised.
pub struct Pos;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
/// Vector type to specify specific functionality relating velocity, like kinetic_energy()
pub struct Vel;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
/// Vector type to specify specific functionality relating acceleration, like conversion to Vel with to_vel()
pub struct Acc;

/// Implementing a Vector and related methods needed for the solvers.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector<T>{
    pub x: Real, 
    pub y: Real, 
    pub z: Real,
    _marker: PhantomData<T>,
}

impl<T> Vector<T> {
    fn retag<U>(self) -> Vector<U> {
        Vector::new(self.x, self.y, self.z)
    } 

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


impl<T> Add<Vector<T>> for Vector<T> {
    type Output = Vector<T>;
    
    fn add(self, other: Vector<T>) -> Vector<T> {
        Vector::new(
            self.x + other.x,
            self.y + other.y,
            self.z + other.z,
        )
    }
}


impl<T> Sub<Vector<T>> for Vector<T> {
    type Output = Vector<T>;
    
    fn sub(self, other: Vector<T>) -> Vector<T> {
        Vector::new(
            self.x - other.x,
            self.y - other.y,
            self.z - other.z,
        )
    }
}

impl<T> Mul<Real> for Vector<T> {
    type Output = Vector<T>;
    
    fn mul(self, other: Real) -> Vector<T> {
        Vector::new(
            self.x * other,
            self.y * other,
            self.z * other,
        )
    }
}

impl<T> Div<Real> for Vector<T> {
    type Output = Vector<T>;

    fn div(self, other: Real) -> Vector<T> {
        Vector::new(
            self.x / other,
            self.y / other,
            self.z / other,
        )
    }
}

impl Vector<Pos> {
    pub fn potential_energy(&self) -> Real{
        -1.0 / self.mag()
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
        let div = r_2 * mag;
        Self {
            x: -distance.x / div,
            y: -distance.y / div,
            z: -distance.z / div,
            _marker: PhantomData,
        }
        // (-distance / (r_2 * mag)).retag::<Acc>()
    }
    
    pub fn to_vel(&self, mult: Real) -> Vector<Vel>{
        (*self * mult).retag::<Vel>()
    }
}