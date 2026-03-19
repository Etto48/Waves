use std::ops::{Add, AddAssign, Div, Index, IndexMut, Mul, Sub, SubAssign};
use crate::simulation::numerical::Numerical;

#[derive(Debug, Clone)]
pub struct Matrix<T> 
where T: Numerical
{
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<T>,
}

impl<T> Matrix<T> where T: Numerical {
    pub fn new(rows: usize, cols: usize, value: T) -> Self {
        Self {
            rows,
            cols,
            data: vec![value; rows * cols],
        }
    }

    pub fn neighbor_weighted_average(&self, row: usize, col: usize) -> T {
        let mut sum = T::zero();
        let mut weight = T::zero();
        let weight_close: T = T::from(1.0).unwrap();
        let weight_far: T = T::from(0.71).unwrap();
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let r = row as isize + dr;
                let c = col as isize + dc;
                if r >= 0 && r < self.rows as isize && c >= 0 && c < self.cols as isize {
                    let n = self[(r as usize, c as usize)];
                    let w = if dr.abs() + dc.abs() == 1 { weight_close } else { weight_far };
                    sum = sum + n * w;
                    weight = weight + w;
                }
            }
        }
        sum / weight
    }

    pub fn sum(&mut self) -> T {
        let mut s = T::zero();
        for x in &self.data {
            s = s + *x;
        }
        s
    }

    pub fn avg(&mut self) -> T {
        self.sum() / T::from(self.data.len()).unwrap()
    }

    pub fn max(&self) -> T {
        let mut m = self.data[0];
        for &x in &self.data {
            if x > m {
                m = x;
            }
        }
        m
    }

    pub fn min(&self) -> T {
        let mut m = self.data[0];
        for &x in &self.data {
            if x < m {
                m = x;
            }
        }
        m
    }

    pub fn apply_kernel(&self, row: usize, col: usize, kernel: &Matrix<T>) -> T {
        let mut sum = T::zero();
        let k_center_row = kernel.rows / 2;
        let k_center_col = kernel.cols / 2;
        for kr in 0..kernel.rows {
            for kc in 0..kernel.cols {
                let r = row as isize + kr as isize - k_center_row as isize;
                let c = col as isize + kc as isize - k_center_col as isize;
                if r >= 0 && r < self.rows as isize && c >= 0 && c < self.cols as isize {
                    sum = sum + self[(r as usize, c as usize)] * kernel[(kr, kc)];
                }
            }
        }
        sum
    }

    pub fn is_boundary(&self, row: usize, col: usize) -> bool {
        row == 0 || row == self.rows - 1 || col == 0 || col == self.cols - 1
    }

    pub fn map<F>(&self, mut f: F) -> Self 
    where F: FnMut(T) -> T
    {
        let data = self.data.iter()
            .map(|&x| f(x))
            .collect();

        Self {
            rows: self.rows,
            cols: self.cols,
            data,
        }
    }
}

impl<T> Index<(usize, usize)> for Matrix<T> where T: Numerical {
    type Output = T;

    fn index(&self, index: (usize, usize)) -> &Self::Output {
        let (row, col) = index;
        &self.data[row * self.cols + col]
    }
}

impl<T> IndexMut<(usize, usize)> for Matrix<T> where T: Numerical {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut Self::Output {
        let (row, col) = index;
        &mut self.data[row * self.cols + col]
    }
}

pub enum MatrixOperationError {
    DimensionMismatch,
}

impl<T> Add for Matrix<T> where T: Numerical {
    type Output = Result<Self, MatrixOperationError>;

    fn add(self, rhs: Self) -> Self::Output {
        if self.rows != rhs.rows || self.cols != rhs.cols {
            return Err(MatrixOperationError::DimensionMismatch);
        }

        let data = self.data.iter()
            .zip(rhs.data.iter())
            .map(|(a, b)| *a + *b)
            .collect();

        Ok(Self {
            rows: self.rows,
            cols: self.cols,
            data,
        })
    }
}

impl<T> Add<T> for Matrix<T> where T: Numerical {
    type Output = Self;

    fn add(self, rhs: T) -> Self::Output {
        self.map(|x| x + rhs)
    }
}

impl<T> AddAssign for Matrix<T> where T: Numerical {
    fn add_assign(&mut self, rhs: Self) {
        if self.rows != rhs.rows || self.cols != rhs.cols {
            panic!("Dimension mismatch in AddAssign");
        }

        for (a, b) in self.data.iter_mut().zip(rhs.data.iter()) {
            *a = *a + *b;
        }
    }
}

impl<T> AddAssign<T> for Matrix<T> where T: Numerical {
    fn add_assign(&mut self, rhs: T) {
        for a in self.data.iter_mut() {
            *a = *a + rhs;
        }
    }
}

impl<T> Sub for Matrix<T> where T: Numerical {
    type Output = Result<Self, MatrixOperationError>;

    fn sub(self, rhs: Self) -> Self::Output {
        if self.rows != rhs.rows || self.cols != rhs.cols {
            return Err(MatrixOperationError::DimensionMismatch);
        }

        let data = self.data.iter()
            .zip(rhs.data.iter())
            .map(|(a, b)| *a - *b)
            .collect();

        Ok(Self {
            rows: self.rows,
            cols: self.cols,
            data,
        })
    }
}

impl<T> Sub<T> for Matrix<T> where T: Numerical {
    type Output = Self;

    fn sub(self, rhs: T) -> Self::Output {
        self.map(|x| x - rhs)
    }
}

impl<T> SubAssign for Matrix<T> where T: Numerical {
    fn sub_assign(&mut self, rhs: Self) {
        if self.rows != rhs.rows || self.cols != rhs.cols {
            panic!("Dimension mismatch in SubAssign");
        }

        for (a, b) in self.data.iter_mut().zip(rhs.data.iter()) {
            *a = *a - *b;
        }
    }
}

impl<T> SubAssign<T> for Matrix<T> where T: Numerical {
    fn sub_assign(&mut self, rhs: T) {
        for a in self.data.iter_mut() {
            *a = *a - rhs;
        }
    }
}

impl<T> Mul<T> for Matrix<T> where T: Numerical {
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        self.map(|x| x * rhs)
    }
}

impl<T> Div<T> for Matrix<T> where T: Numerical {
    type Output = Self;

    fn div(self, rhs: T) -> Self::Output {
        self.map(|x| x / rhs)
    }
}

impl<T> std::fmt::Display for Matrix<T> where T: Numerical + std::fmt::Display {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Matrix ({}x{}): [", self.rows, self.cols)?;
        for row in 0..self.rows {
            write!(f, "  [")?;
            for col in 0..self.cols {
                if col < self.cols - 1 {
                    write!(f, "{:<10.3}, ", self[(row, col)])?;
                } else {
                    write!(f, "{:<10.3} ", self[(row, col)])?;
                }
            }
            if row < self.rows - 1 {
                writeln!(f, "],")?;
            } else {
                writeln!(f, "]")?;
            }
        }
        writeln!(f, "]")?;
        Ok(())
    }
}