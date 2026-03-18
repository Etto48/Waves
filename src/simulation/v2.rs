use std::ops::{Add, Div, Mul, Sub};

use num_traits::real::Real;

#[derive(Debug, Clone, Copy)]
pub struct V2<T> where T: Real {
    pub x: T,
    pub y: T,
}

impl<T> V2<T> where T: Real {
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    pub fn dot(self, rhs: &Self) -> T {
        self.x * rhs.x + self.y * rhs.y
    }

    pub fn norm(self) -> T {
        self.dot(&self).sqrt()
    }

    pub fn normalize(self) -> Self {
        let norm = self.norm();
        if norm == T::zero() {
            Self { x: T::zero(), y: T::zero() }
        } else {
            Self { x: self.x / norm, y: self.y / norm }
        }
    }
}

impl<T> Add for V2<T> where T: Real {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<T> Sub for V2<T> where T: Real {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<T> Mul for V2<T> where T: Real {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
        }
    }
}

impl<T> Div for V2<T> where T: Real {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
        }
    }
}