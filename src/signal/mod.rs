mod transform;
mod mix;
mod frame;
mod resample;
mod filter;
pub mod signal;

#[cfg(test)]
mod tests {
    use std::{fs::File, io::{BufReader, Read}};
    use num::complex::Complex64;
    use crate::{complex::transform::FftDirection, signal::signal::{Signal, SignalShape}};

    fn _read_f64_from_file(file: &str) -> Vec<f64> {
        let mut input = BufReader::new(
            File::open(file).expect("Failed to open file")
        );
        let mut data = Vec::<f64>::new();
        loop {
            use std::io::ErrorKind;
            let mut buffer = [0u8; std::mem::size_of::<f64>()];
            let res = input.read_exact(&mut buffer);
            match res {
                Err(error) if error.kind() == ErrorKind::UnexpectedEof => break,
                _ => {}
            }
            res.expect("Unexpected error during read");
            let val = f64::from_le_bytes(buffer);
            data.push(val);
        }
        data
    }

    fn read_complex_from_file(file: &str) -> Vec<Complex64> {
        let mut input = BufReader::new(
            File::open(file).expect("Failed to open file")
        );
        let mut data = Vec::<Complex64>::new();
        loop {
            use std::io::ErrorKind;
            let mut buffer = [0u8; std::mem::size_of::<f64>()];
            let res = input.read_exact(&mut buffer);
            match res {
                Err(error) if error.kind() == ErrorKind::UnexpectedEof => break,
                _ => {}
            }
            res.expect("Unexpected error during read");
            let re = f64::from_le_bytes(buffer);
            let res = input.read_exact(&mut buffer);
            match res {
                Err(error) if error.kind() == ErrorKind::UnexpectedEof => break,
                _ => {}
            }
            let im = f64::from_le_bytes(buffer);
            data.push(Complex64::new(re, im));
        }
        data
    }
    #[test]
    fn it_transforms_dft() {
        let data = read_complex_from_file("/home/sen/Projects/RS170/sine_wave.complex64");
        let signal = Signal::with_data(
            SignalShape::OneDimensional(data.len()),
            data);

        let dft = signal.dft();
        dft.dump_to_file("/home/sen/Projects/RS170/sine_wave_dft.complex64").unwrap();
    }
    
    #[test]
    fn it_transforms_fft_radix2() {
        let data = read_complex_from_file("/home/sen/Projects/RS170/sine_wave.complex64");
        let signal = Signal::with_data(
            SignalShape::OneDimensional(data.len()),
            data);
        
        let fft = signal.radix2_fft(FftDirection::Forward);
        fft.dump_to_file("/home/sen/Projects/RS170/sine_wave_fft.complex64").unwrap();

        let ifft = fft.radix2_fft(FftDirection::Inverse);
        ifft.dump_to_file("/home/sen/Projects/RS170/sine_wave_recovered.complex64").unwrap();
    }
    
    #[test]
    fn it_transforms_fft_czt() {
        let data = read_complex_from_file("/home/sen/Projects/RS170/sine_wave.complex64");
        let signal = Signal::with_data(
            SignalShape::OneDimensional(data.len()),
            data);

        let fft = signal.czt(FftDirection::Forward);
        fft.dump_to_file("/home/sen/Projects/RS170/sine_wave_fft.complex64").unwrap();

        let ifft = fft.czt(FftDirection::Inverse);
        ifft.dump_to_file("/home/sen/Projects/RS170/sine_wave_recovered.complex64").unwrap();
    }
    
    #[test]
    fn it_transforms_fft_mixed() {
        let data = read_complex_from_file("/home/sen/Projects/RS170/sine_wave.complex64");
        let signal = Signal::with_data(
            SignalShape::OneDimensional(data.len()),
            data);

        let fft = signal.fft(FftDirection::Forward);
        fft.dump_to_file("/home/sen/Projects/RS170/sine_wave_fft.complex64").unwrap();

        let ifft = fft.fft(FftDirection::Inverse);
        ifft.dump_to_file("/home/sen/Projects/RS170/sine_wave_recovered.complex64").unwrap();
    }
}