pub struct Resampler {
    in_rate: u32,
    out_rate: u32,
    step: f64,
    pos: f64,
    prev: f32,
    has_prev: bool,
}

impl Resampler {
    pub fn new(in_rate: u32, out_rate: u32) -> Self {
        let in_rate = in_rate.max(1);
        let out_rate = out_rate.max(1);
        Self {
            in_rate,
            out_rate,
            step: in_rate as f64 / out_rate as f64,
            pos: 0.0,
            prev: 0.0,
            has_prev: false,
        }
    }

    pub fn set_in_rate(&mut self, in_rate: u32) {
        let in_rate = in_rate.max(1);
        if in_rate != self.in_rate {
            self.in_rate = in_rate;
            self.step = in_rate as f64 / self.out_rate as f64;
            self.pos = 0.0;
            self.prev = 0.0;
            self.has_prev = false;
        }
    }

    pub fn process(&mut self, input: &[f32], out: &mut Vec<f32>) {
        if input.is_empty() {
            return;
        }
        if self.in_rate == self.out_rate {
            out.extend_from_slice(input);
            return;
        }
        if !self.has_prev {
            self.prev = input[0];
            self.has_prev = true;
        }
        let len = input.len() as f64;
        while self.pos < len {
            let idx = self.pos.floor() as isize;
            let frac = (self.pos - self.pos.floor()) as f32;
            let a = if idx <= 0 {
                self.prev
            } else {
                input[(idx - 1) as usize]
            };
            let b = input[idx.min(input.len() as isize - 1) as usize];
            out.push(a + (b - a) * frac);
            self.pos += self.step;
        }
        self.pos -= len;
        self.prev = *input.last().unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::Resampler;

    #[test]
    fn passthrough_16k() {
        let mut r = Resampler::new(16_000, 16_000);
        let mut out = Vec::new();
        r.process(&[0.1, 0.2, 0.3], &mut out);
        assert_eq!(out, vec![0.1, 0.2, 0.3]);
    }

    #[test]
    fn downsample_48k_to_16k() {
        let mut r = Resampler::new(48_000, 16_000);
        let input = vec![0.5; 48_000];
        let mut out = Vec::new();
        r.process(&input, &mut out);
        assert!((out.len() as isize - 16_000).abs() <= 1);
        assert!(out.iter().all(|&x| (x - 0.5).abs() < 1e-5));
    }

    #[test]
    fn downsample_44100_to_16k_streaming() {
        let mut r = Resampler::new(44_100, 16_000);
        let mut out = Vec::new();
        for _ in 0..10 {
            let chunk = vec![0.25; 4410];
            r.process(&chunk, &mut out);
        }
        assert!((out.len() as isize - 16_000).abs() <= 2);
    }
}
