use num::complex::Complex64;

use crate::signal::signal::Signal;
use crate::sample::Sample;
use crate::signal::signal::SignalShape;
use crate::complex::transform::FftDirection;
use crate::complex::mix::SignalPadding;

impl <S: Sample> Signal<S> {
    pub fn pad_to(&mut self, size: usize) {
        match self.shape {
            SignalShape::OneDimensional(_) => {
                self.data.resize(size, S::ZERO);
                self.shape = SignalShape::OneDimensional(size);
            }
            SignalShape::TwoDimensional(_width, _height) => {
                unimplemented!()
            }
        } 
    }

    pub fn mul(&self, other: Self) -> Self {
        let mut data = Vec::<S>::new();
        for (s, o) in self.data.iter().zip(other.data.iter()) {
            data.push(s.mul(*o)); 
        }
        Signal::with_data(self.shape, data)
    }

    fn convolve_t(&self, kernel: &Signal<S>) -> Signal<S> {
        let mut output = Signal::new(SignalShape::OneDimensional(self.data.len() + kernel.data.len() - 1));
        let kl = kernel.data.len();
        let sl = self.data.len();
        let ol = self.data.len() + kernel.data.len();
        
        let (a, b) = if sl >= kl {
            (self, kernel)
        } else {
            (kernel, self)
        };
        
        let al = a.data.len();
        let bl = b.data.len();
        
        for k in 0..ol {
            let mut sum = S::ZERO;
            let r = if k < al { 0..k + 1 } else { k - al + 1..al };
            for i in r {
                sum = sum.add(a.data[i].mul(b.data[bl - 1 - i]));
            }
            output.data.push(sum);
        }
        output
    }
    
    // TODO: improve space complexity
    fn convolve_f(&self, mut kernel: Signal<S>, padding_type: SignalPadding) -> Signal<Complex64> {
        let mut signal = self.clone();

        let n = signal.data.len();
        let m = kernel.data.len();
        
        let l = match padding_type {
            SignalPadding::Valid => n - m + 1,
            SignalPadding::Same => n,
            SignalPadding::Full => n + m + 1
        };

        signal.pad_to(l);
        kernel.pad_to(l);

        let fft_s = signal.fft(FftDirection::Forward);        
        let fft_k = kernel.fft(FftDirection::Forward);

        let res = fft_s.mul(fft_k);
        res.fft(FftDirection::Inverse)
    }
}