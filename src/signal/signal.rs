use std::fs::File;
use std::io::Write;
use std::fmt;
use num::complex::Complex64;
use num::Complex;

use crate::sample::Sample;

#[derive(Copy, Clone, Debug)]
pub enum SignalShape {
    OneDimensional(usize),
    TwoDimensional(usize, usize),
}

impl SignalShape {
    pub fn radius(&self) -> usize {
        match self {
            SignalShape::OneDimensional(length) => (length - 1) / 2,
            SignalShape::TwoDimensional(width, _) => (width - 1) / 2
        }
    }
}

pub struct RowsIter<'a, S: Sample> {
    data: &'a [S],
    width: usize,
    current_row: usize,
    total_rows: usize
}

impl<'a, S: Sample> Iterator for RowsIter<'a, S> {
    type Item = &'a[S];
    fn next(&mut self) -> Option<Self::Item> {
        if self.current_row < self.total_rows {
            let start = self.current_row * self.width;     
            let end = start + self.width;
            self.current_row += 1;
            Some(&self.data[start..end])
        } else {
            None
        }
    }
}

pub struct RowsIterMut<'a, S: Sample> {
    data: &'a mut [S],
    width: usize,
    current_row: usize,
    total_rows: usize
}

impl<'a, S: Sample> Iterator for RowsIterMut<'a, S> {
    type Item = &'a mut [S];
    fn next(&mut self) -> Option<Self::Item> {
        if self.current_row < self.total_rows {
            let start = self.current_row * self.width;     
            self.current_row += 1;
            Some(unsafe { 
                std::slice::from_raw_parts_mut(self.data.as_mut_ptr().add(start), self.width)
            })
        } else {
            None
        }
    }
}

#[derive(Debug, Clone)]
pub struct Signal<S: Sample> {
    pub shape: SignalShape,
    pub data: Vec<S>
}

impl<'a, S: Sample + fmt::Debug> fmt::Display for Signal<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.shape {
            SignalShape::OneDimensional(_) => write!(f, "{:02x?}", self.data),
            SignalShape::TwoDimensional(width, height) => {
                for y in 0..height {
                    write!(f, "{:02x?}\n", &self.data.get((y * width)..(y * width + width)))?;
                }
                Ok(())
            }
        }
    }
}

impl<'a, S: Sample> Signal<S> {
    // ----- Initialization -----
    pub fn new(shape: SignalShape) -> Self {
        let data_size = match shape {
            SignalShape::OneDimensional(length) => length,
            SignalShape::TwoDimensional(width, height) => width * height
        };
        Signal {
            shape, 
            data: Vec::<S>::with_capacity(data_size)
        }
    }

    pub fn with_data(shape: SignalShape, data: Vec<S>) -> Self {
        Signal {
            shape, 
            data
        }
    }

    // ----- Dimensional iteration -----
    pub fn iter_rows(&'a self) -> RowsIter<'a, S> {
        match self.shape {
            SignalShape::OneDimensional(length) => {
                RowsIter {
                    data: &self.data,
                    width: length,
                    current_row: 0,
                    total_rows: 1
                }
            }
            SignalShape::TwoDimensional(width, height) => {
                RowsIter {
                    data: &self.data,
                    width,
                    current_row: 0,
                    total_rows: height
                }
            }
        }
    }

    pub fn iter_rows_mut(&'a mut self) -> RowsIterMut<'a, S> {
        match self.shape {
            SignalShape::OneDimensional(length) => {
                RowsIterMut {
                    data: self.data.as_mut_slice(),
                    width: length,
                    current_row: 0,
                    total_rows: 1
                }
            }
            SignalShape::TwoDimensional(width, height) => {
                RowsIterMut {
                    data: self.data.as_mut_slice(),
                    width,
                    current_row: 0,
                    total_rows: height
                }
            }
        }
    }
    
    // ----- I/O -----
    pub fn dump_to_file(&self, filename: &str) -> Result<(), std::io::Error>{
        let mut f = File::create(filename)?;
        for sample in &self.data {
            sample.write_to_file(&mut f)?;
        } 
        Ok(())
    }
}

impl Sample for num::complex::Complex64 {
    const ZERO: Self = Complex64 { re: 0.0, im: 0.0 };

    fn add(&self, other: Self) -> Self {
        self + other
    }
    fn depth() -> usize {
        1
    }
    fn scale_f32(&self, scalar: f32) -> Self {
        self * Complex::new(scalar as f64, 0.0)
    }
    fn sub(&self, other: Self) -> Self {
        self - other
    }
    fn mul(&self, other: Self) -> Self {
        self * other
    }
    fn to_complex(&self) -> num::complex::Complex64 {
        *self
    }
    fn to_f32(&self) -> f32 {
        unimplemented!()
    }
    fn magnitude(&self) -> f32 {
        (self.re.powi(2) + self.im.powi(2)).sqrt() as f32
    }
    fn write_to_file(&self, f: &mut File) -> Result<(), std::io::Error> {
        f.write(&self.re.to_le_bytes())?;
        f.write(&self.im.to_le_bytes())?;
        Ok(())
    }
}
