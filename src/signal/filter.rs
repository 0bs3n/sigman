/*
impl <S: Sample> Signal<S> {
    pub fn filter_in_place(&mut self, kernel: &Kernel) {
        let mut window = Signal::new(kernel.shape);

        for i in 0..self.data.len() {
            self.window(i, kernel.shape, &mut window.data);
            let sample = window.convolve(kernel);
            self.data[i] = sample;
        }
    }

    pub fn filter(&self, kernel: &Kernel) -> Signal<S> {
        let mut output = Vec::<S>::new();
        let mut window = Signal::new(kernel.shape);
        for i in 0..self.data.len() {
            window.data.clear();
            self.window(i, kernel.shape, &mut window.data);
            let sample = window.convolve(kernel);
            // let sample = S::convolve(&window.data, &kernel.data);
            output.push(sample);
        }
        Signal::with_data(kernel.shape, output)
    }
    
    fn convolve(&self, kernel: &Kernel) -> S {
        // TODO: shape and length validation, should match exactly
        let mut output = S::zero();
        for i in 0..self.data.len() {
            output = output.add(self.data[i].scale_f32(kernel.data[i]));
        }
        output
    }
}
*/