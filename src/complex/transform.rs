use std::f64::consts::PI;
use num::{complex::Complex64, Complex};
use prime_factorization::Factorization;

macro_rules! reverse_bits {
    ($val:ident, $width:ident, $type:ty) => {
        $val.reverse_bits() >> (<$type>::BITS - $width)
    };
}

fn _major_order_reverse(width: usize, height: usize, index: usize) -> usize {
    let row = index / width;
    let col = index % width;
    col * height + row
}

fn _major_minor_transpose_slice_in_place(data: &mut [Complex64], width: usize, height: usize) {
    let scratch = data.to_vec();
    for i in 0..data.len() {
        let ri = _major_order_reverse(width, height, i);
        data[ri] = scratch[i];
    }
}

pub(crate) fn major_minor_swap_slice_in_place(data: &mut [Complex64], width: usize, height: usize) {
    let scratch = data.to_vec();
    for row in 0..height {
        for col in 0..width {
            let src_i = row * width + col;
            let dst_i = col * height + row;
            data[dst_i] = scratch[src_i];
        }
    }
}

fn bit_reverse_slice(src: &[Complex64], dst: &mut [Complex64]) {
    let n = src.len();
    if n == 0 { return; }

    let bits = src.len().trailing_zeros();

    for i in 0..n {
        let ri = reverse_bits!(i, bits, usize);
        dst[ri] = src[i];
    }
}

pub(crate) fn bit_reverse_slice_in_place(data: &mut [Complex64]) {
    let n = data.len();
    if n == 0 { return; }

    let bits = n.trailing_zeros();
    
    for i in 0..n {
        let ri = reverse_bits!(i, bits, usize);
        if i < ri {
            data.swap(i, ri);
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub enum FftDirection {
    Forward,
    Inverse
}

impl FftDirection {
    pub fn invert(self) -> Self {
        match self {
            Self::Forward => Self::Inverse,
            Self::Inverse => Self::Forward
        }
    }
    
    pub fn sign(self) -> f64 {
        match self {
            Self::Forward => -1.0,
            Self::Inverse => 1.0
        }
    }
}

/*
 * Xk = sum(n = 0, N - 1) xn * e^(-i2pikn)/N
*/
#[allow(non_snake_case)]
pub fn dft(x: &[Complex64], X: &mut [Complex64]) {
    let N = x.len();
    for k in 0..N {
        let mut sum = Complex::new(0.0, 0.0);
        for n in 0..N {
            let cn = Complex::new(
                0.0, 
                ((-1.0 /*i*/ * 2.0 * PI) * k as f64 * n as f64) / N as f64
            ).exp();
            sum += cn * x[n];
        }
        X[k] = sum;
    }
}

// There's some room for improves space complexity here, currently
// copying into new buffer `a` from `x` for convenience in strided
// calls
#[allow(non_snake_case)]
pub fn czt(x: &mut [Complex64], N: usize, D: FftDirection, S: usize, O: usize) {
    let mut a = Vec::<Complex64>::with_capacity(N);
    let mut c = Vec::<Complex64>::with_capacity(N);

    let sign = match D {
        FftDirection::Forward => -1.0,
        FftDirection::Inverse => 1.0
    };

    for n in 0..N {
        let global_n = O + n * S;
        let chirp = Complex::new(0.0, sign * PI / N as f64 * n.pow(2) as f64).exp();
        a.push(x[global_n] * chirp);
        let chirp_conjugate = Complex::new(0.0, -sign * (PI / N as f64) * n.pow(2) as f64).exp();
        c.push(chirp_conjugate);
    }

    let M = (2 * N - 1).next_power_of_two();
    let cz = Complex::new(0.0, 0.0);

    a.resize(M, cz);
    c.resize(M, cz);

    for n in 1..N {
        c[M - n] = c[n];
    }

    radix2_fft_iterative_dit(&mut a, D);
    radix2_fft_iterative_dit(&mut c, D);

    for (ax, cx) in a.iter_mut().zip(c) {
        *ax = *ax * cx;
    }
    
    radix2_fft_iterative_dit(&mut a, D.invert());
    
    let scaling = match D {
        FftDirection::Forward => 1.0,
        FftDirection::Inverse => M as f64 / N as f64
    };

    for k in 0..N {
        x[O + k * S] = a[k] * Complex::new(0.0, sign * PI / N as f64 * k.pow(2) as f64).exp() * scaling;
    }

}

#[allow(non_snake_case)]
pub fn radix2_fft_recursive(x: &[Complex64], mut X: &mut [Complex64], N: usize, S: usize, D: FftDirection) {
    if N == 1 {
        X[0] = x[0];
    } else {
        let M = N / 2;
        radix2_fft_recursive(&x, &mut X, M, S * 2, D);
        radix2_fft_recursive(&x[S..], &mut X[M..N], M, S * 2, D);

        let sign = match D {
            FftDirection::Forward => -1.0,
            FftDirection::Inverse => 1.0,
        };
    
        for k in 0..M {
            let W = Complex::new(0.0, (sign * 2.0 * PI * k as f64) / N as f64).exp();                 
            let a = X[k];
            let b = X[k + M];
            let A = a + b * W;
            let B = a - b * W;
            X[k] = A;
            X[k + M] = B;
        }
    }

    // TODO: this is ugly, better way to do this?
    if N == x.len() {
        match D {
            FftDirection::Forward => {}
            FftDirection::Inverse => {
                for k in 0..N {
                    X[k] = X[k] / N as f64;
                }
            }
        }
    }
}

#[allow(non_snake_case)]
pub fn radix2_fft_iterative_dit(x: &mut [Complex64], D: FftDirection) {
    bit_reverse_slice_in_place(x);
    let sign = D.sign();
    let L = x.len();
    let mut N = 2;
    while N <= x.len() {
        let M = N / 2;
        for m in (0..L).step_by(N) {
            for k in 0..M {
                let W = Complex::new(0.0, sign * 2.0 * PI * k as f64 / N as f64).exp();
                let a = x[m + k];
                let b = x[m + k + M];
                x[m + k] = a + b * W;
                x[m + k + M] = a - b * W;
            } 
        }
        N <<= 1;
    }
    
    match D {
        FftDirection::Forward => {}
        FftDirection::Inverse => {
            for k in 0..L {
                x[k] = x[k] / L as f64;
            }
        }
    }
}

#[allow(non_snake_case)]
pub fn radix2_fft_iterative_dif(x: &mut [Complex64], D: FftDirection) {
    let sign = D.sign();
    let mut N = x.len();
    while N >= 2 {
        let M = N / 2;
        for m in (0..x.len()).step_by(N) {
            for k in 0..M {
                let W = Complex::new(0.0, sign * 2.0 * PI * k as f64 / N as f64).exp();
                let a = x[m + k];
                let b = x[m + k + M];
                x[m + k] = a + b;
                x[m + k + M] = (a - b) * W;
            }
        }
        N >>= 1;
    }

    match D {
        FftDirection::Forward => {}
        FftDirection::Inverse => {
            for k in 0..x.len() {
                x[k] = x[k] / x.len() as f64;
            }
        }
    }
    bit_reverse_slice_in_place(x);
}

fn get_plan_fft(length: usize) -> (usize, usize) {
    let factors = Factorization::run(length as u128).factors;
    let mut power_of_2_factor: usize = 1;
    let mut other_factor: usize = 1;
    for factor in factors {
        if factor == 2 { power_of_2_factor *= 2; } 
        else { other_factor *= factor as usize; }
    }
    (power_of_2_factor, other_factor)
}

#[allow(non_snake_case)]
pub fn fft(x: &mut [Complex64], direction: FftDirection) {
    let N = x.len();

    let (power_of_2_factor, other_factor) = get_plan_fft(N);
    let width = other_factor;
    let height = power_of_2_factor;
    
    // perfect power of 2
    if other_factor == 1 && power_of_2_factor != 1 {
        radix2_fft_iterative_dit(x, direction);
    }
    // no powers of 2 in factors
    if power_of_2_factor == 1 && other_factor != 1 {
        czt(x, N, direction, 1, 0);
    }
    
    // reorder array from natural (row-major) to column-major, to
    // accomodate radix2 DIT fft which requires column-major order for
    // correct output ordering.
    major_minor_swap_slice_in_place(x, other_factor, power_of_2_factor);
    
    // perform radix2 FFT for each column
    for col in (0..N).step_by(height) {
        radix2_fft_iterative_dit(&mut x[col..col + height], direction); 
    }

    // apply twiddle factor correction for each sample with n and k terms
    // calculated in column-major order to accomodate previous reordering
    for row in 1..height {
        for col in 1..width {
            let nk = col * height + row;
            let w = 
                Complex::new(0.0, direction.sign() * 2.0 * PI * (col as f64 * row as f64) / N as f64).exp();
            x[nk] *= w;
        }
    }

    // perform bluestein fft on each row, iterating over the height of the
    // matrix in column major order. Bluestein takes in stride and offset
    // as arguments to internally handle the column-major ordering
    for row in 0..height {
        czt(x, other_factor, direction, height, row);
    }
}