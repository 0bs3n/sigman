use std::{fmt::Debug, fs::File};

pub trait Sample: Debug + Copy {
    const ZERO: Self;

    fn scale_f32(&self, scalar: f32) -> Self;
    fn add(&self, other: Self) -> Self;
    fn sub(&self, other: Self) -> Self;
    fn mul(&self, other: Self) -> Self;
    fn depth() -> usize;
    fn to_f32(&self) -> f32;
    fn to_complex(&self) -> num::complex::Complex64;
    fn magnitude(&self) -> f32;
    fn write_to_file(&self, f: &mut File) -> Result<(), std::io::Error>;
}