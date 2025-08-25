use crate::sample::Sample;
use crate::signal::signal::{Signal, SignalShape};

impl <S: Sample> Signal<S> {
    fn get_frame(&self, frame_center: usize, frame_shape: SignalShape, output: &mut Vec<S>) {
        output.clear();
        match self.shape {
            SignalShape::OneDimensional(signal_length) => {
                let c = frame_center as isize;
                let r = frame_shape.radius() as isize;
                let mut fi: usize;
                for i in c - r ..= c + r {
                    if i < 0 { fi = 0 }
                    else if i as usize >= signal_length { fi = signal_length - 1 }
                    else { fi = i as usize }
                    output.push(self.data[fi]);
                }
            }
            SignalShape::TwoDimensional(width, height) => {
                let c = frame_center as isize;
                let yc = (c as usize / width) as isize;
                let xc = (c as usize % width) as isize;
                let r = frame_shape.radius() as isize;
                let mut fy: usize;
                let mut fx: usize;
                for y in yc - r ..= yc + r {
                    for x in xc - r ..= xc + r {
                        if y < 0                     { fy = 0 }
                        else if y as usize >= height { fy = height - 1 }
                        else                         { fy = y as usize }

                        if x < 0                    { fx = 0 }
                        else if x as usize >= width { fx = width - 1 }
                        else                        { fx = x as usize }

                        let i = (fy * width) + fx;

                        output.push(self.data[i]);
                    }
                }
            }
        }
    }
}