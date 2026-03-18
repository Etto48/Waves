use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use num_traits::real::Real;

pub trait Numerical: 
    Clone + 
    Copy + 
    Add<Output = Self> +
    AddAssign<Self> +
    Sub<Output = Self> + 
    SubAssign<Self> +
    Mul<Output = Self> + 
    MulAssign<Self> +
    Div<Output = Self> +
    DivAssign<Self> +
    Real
{}

impl<T> Numerical for T where T: 
    Clone + 
    Copy + 
    Add<Output = Self> + 
    AddAssign<Self> +
    Sub<Output = Self> + 
    SubAssign<Self> +
    Mul<Output = Self> + 
    MulAssign<Self> +
    Div<Output = Self> + 
    DivAssign<Self> +
    Real
{}