use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

pub struct SpscRing {
    buf: Box<[std::cell::UnsafeCell<f32>]>,
    mask: usize,
    head: AtomicUsize,
    tail: AtomicUsize,
    dropped: AtomicU64,
}

unsafe impl Send for SpscRing {}
unsafe impl Sync for SpscRing {}

impl SpscRing {
    pub fn with_capacity_pow2(pow2_cap: usize) -> Self {
        assert!(pow2_cap.is_power_of_two() && pow2_cap >= 1024);
        let buf = (0..pow2_cap)
            .map(|_| std::cell::UnsafeCell::new(0.0))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self {
            buf,
            mask: pow2_cap - 1,
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            dropped: AtomicU64::new(0),
        }
    }

    pub fn push(&self, samples: &[f32]) -> usize {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Acquire);
        let free = self.buf.len().saturating_sub(head.wrapping_sub(tail));
        let n = samples.len().min(free);
        if n < samples.len() {
            self.dropped
                .fetch_add((samples.len() - n) as u64, Ordering::Relaxed);
        }
        for (i, &s) in samples[..n].iter().enumerate() {
            let idx = head.wrapping_add(i) & self.mask;
            unsafe {
                *self.buf[idx].get() = s;
            }
        }
        self.head.store(head.wrapping_add(n), Ordering::Release);
        n
    }

    pub fn pop_into(&self, out: &mut [f32]) -> usize {
        let tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Acquire);
        let avail = head.wrapping_sub(tail);
        let n = avail.min(out.len());
        for (i, slot) in out[..n].iter_mut().enumerate() {
            let idx = tail.wrapping_add(i) & self.mask;
            unsafe {
                *slot = *self.buf[idx].get();
            }
        }
        self.tail.store(tail.wrapping_add(n), Ordering::Release);
        n
    }

    pub fn is_empty(&self) -> bool {
        self.head.load(Ordering::Acquire) == self.tail.load(Ordering::Acquire)
    }

    pub fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::SpscRing;

    #[test]
    fn roundtrip_and_wrap() {
        let ring = SpscRing::with_capacity_pow2(1024);
        let a: Vec<f32> = (0..700).map(|i| i as f32).collect();
        assert_eq!(ring.push(&a), 700);
        let mut out = vec![0.0; 500];
        assert_eq!(ring.pop_into(&mut out), 500);
        assert_eq!(out[0], 0.0);
        assert_eq!(out[499], 499.0);

        let b: Vec<f32> = (700..1400).map(|i| i as f32).collect();
        assert_eq!(ring.push(&b), 700);
        let mut rest = vec![0.0; 1024];
        assert_eq!(ring.pop_into(&mut rest), 900);
        assert_eq!(rest[0], 500.0);
        assert_eq!(rest[899], 1399.0);
        assert_eq!(ring.dropped(), 0);
    }

    #[test]
    fn overflow_counts_dropped() {
        let ring = SpscRing::with_capacity_pow2(1024);
        let big = vec![1.0; 1200];
        assert_eq!(ring.push(&big), 1024);
        assert_eq!(ring.dropped(), 176);
    }
}
