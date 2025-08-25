use crate::interpolate;
use crate::sample::Sample;
use crate::signal::signal::{Signal, SignalShape};

pub enum SamplingMethod {
    Point,
    Linear,
    Bilinear
}

impl <S: Sample> Signal<S> {
    pub fn resample(&self, scale: f32, sampling_method: SamplingMethod, output: &mut Signal<S>) {
        output.data.clear();
        match self.shape {
            SignalShape::OneDimensional(length) => {
                // TODO: is this correct? Should we leave it at 0?
                let mut x = if scale > 1f32 { 0.5 } else { 0.0 };
                let step = 1.0 / scale;

                while x < length as f32 {
                    match sampling_method {
                        SamplingMethod::Point => {
                            if x == 0.0 {
                                output.data.push(self.data[x as usize]);
                            } else if x >= length as f32 {
                                output.data.push(self.data[length - 1]) 
                            } else {
                                output.data.push(self.data[x as usize]);
                            }
                        }
                        SamplingMethod::Linear => {
                            let x1 = x as usize;
                            let y;
                            if x >= (self.data.len() - 1) as f32 {
                                // linear extrapolation
                                let x0 = (x - 1.0) as usize;
                                let preceeding_val = interpolate::linear_interpolate(x0 as f32, &self.data[x0], x1 as f32, &self.data[x1], x);
                                let inc = self.data[x1].sub(preceeding_val);
                                y = self.data[x1].sub(inc);
                            } else {
                                let x2 = (x + 1.0) as usize;
                                y = interpolate::linear_interpolate(x1 as f32, &self.data[x1], x2 as f32, &self.data[x2], x);
                            }
                            output.data.push(y);
                        }
                        _ => panic!("unsupported sampling method")
                    }
                    x += step;
                }
                output.shape = SignalShape::OneDimensional(output.data.len());
            }
            SignalShape::TwoDimensional(width, height) => {
                let new_width  = (width as f32 * scale) as usize;
                let new_height = (height as f32 * scale) as usize;
                match sampling_method {
                    SamplingMethod::Bilinear => {
                        for dy in 0..new_height {
                            let sy = (dy as f32 / (new_height - 1) as f32 ) * (height - 1) as f32;

                            // TODO: avoid ceil() call here
                            if sy.ceil() >= height as f32 { break }

                            for dx in 0..new_width {
                                let sx = (dx as f32 / (new_width - 1) as f32 ) * (width - 1) as f32;
                                let (x1, x2, y1, y2) = interpolate::bilinear_interpolate_get_neighbors(sx, sy);

                                let q11 = self.data[x1 + (y1 * width)];
                                let q21 = self.data[x2 + (y1 * width)];
                                let q12 = self.data[x1 + (y2 * width)];
                                let q22 = self.data[x2 + (y2 * width)];
                                let p = interpolate::bilinear_interpolate(x1 as f32, y1 as f32, x2 as f32, y2 as f32, &q11, &q21, &q12, &q22, sx, sy);

                                output.data.push(p);
                            }
                        }
                    }
                    _ => panic!("unsupported sampling method")
                }
                output.shape = SignalShape::TwoDimensional(new_width, new_height);
            }
        }
    }
}