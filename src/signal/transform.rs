use num::complex::Complex64;

use super::signal::Signal;
use crate::{sample::Sample, complex::transform::{self, FftDirection}};

impl <S: Sample> Signal<S> {
    pub fn to_complex64(&self) -> Signal<Complex64> {
        Signal::with_data(self.shape, self.data.iter().map(|x| x.to_complex()).collect()) 
    }

    pub fn dft(&self) -> Signal<Complex64> {
        let mut dft = self.to_complex64();
        transform::dft(&dft.data.clone(), &mut dft.data);
        dft
    }
    
    pub fn fft(&self, direction: FftDirection) -> Signal<Complex64> {
        let mut fft = self.to_complex64();
        transform::fft(&mut fft.data, direction); 
        fft
    }
    
    pub fn radix2_fft(&self, direction: FftDirection) -> Signal<Complex64> {
        assert!(
            self.data.len().is_power_of_two(), 
            "Signal::radix2_fft may only be called on signals whose length is an exact power of 2. Use Signal::fft for other lengths."
        );
        let mut fft = self.to_complex64();
        transform::radix2_fft_iterative_dit(&mut fft.data, direction);
        fft
    }
    
    pub fn czt(&self, direction: FftDirection) -> Signal<Complex64> {
        let mut fft = self.to_complex64();
        transform::czt(&mut fft.data, self.data.len(), direction, 1, 0);
        fft
    }

}