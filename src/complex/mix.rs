use num::complex::Complex64;

pub enum SignalPadding {
    Valid,
    Same,
    Full 
}

pub fn convolve_t(signal: &[Complex64], kernel: &[Complex64], out: &mut [Complex64], padding_type: SignalPadding) {
    let _ = padding_type;
    let kl = kernel.len();
    let sl = signal.len();
    
    let (a, b) = if sl >= kl {
        (signal, kernel)
    } else {
        (kernel, signal)
    };
    
    let al = a.len();
    let bl = b.len();

    let ol = kl + sl;
    
    
    for k in 0..ol {
        let mut sum = Complex64::ZERO;
        let r = 
            if k < al { 0..k + 1 } else { k - al + 1..al };
        for i in r {
            sum = sum + a[i] * b[bl - 1 - i];
        }
        out[k] = sum;
    }
}

/*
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
*/