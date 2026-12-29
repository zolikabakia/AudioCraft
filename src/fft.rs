//! The FFT AudioCraft uses: craft-audio-dsp's radix-2 transform (craft-libs), behind the small
//! interface the spectral code was written against (planned once, shared, `process` in place on
//! complex samples). Sizes are powers of two, as every caller asks for; forward and inverse are
//! unscaled, as before.

use num_complex::Complex;
use std::sync::{Arc, Mutex};

pub struct Fft {
    plan: craft_audio_dsp::fft::Fft,
    /// The size the plan has (craft's own size getter is test-only).
    size: usize,
    inverse: bool,
    /// Split real and imaginary parts for the transform (kept, so `process` does not allocate).
    scratch: Mutex<(Vec<f32>, Vec<f32>)>,
}

fn plan(n: usize, inverse: bool) -> Arc<Fft> {
    use craft_audio_dsp::fft::Fft as Plan;
    // the size `Plan::new` plans: `n` rounded up to a power of two, 2 to `MAX_SIZE`
    let size = n.clamp(2, Plan::MAX_SIZE).next_power_of_two();
    Arc::new(Fft {
        plan: Plan::new(n),
        size,
        inverse,
        scratch: Mutex::new((vec![0.0; size], vec![0.0; size])),
    })
}

/// A forward transform of `n` points (a power of two).
pub fn forward(n: usize) -> Arc<Fft> {
    plan(n, false)
}

/// An inverse transform of `n` points (a power of two), unscaled.
pub fn inverse(n: usize) -> Arc<Fft> {
    plan(n, true)
}

impl Fft {
    /// Transform the first `len()` values of `buf` in place; a shorter buffer is left as it is.
    pub fn process(&self, buf: &mut [Complex<f32>]) {
        let n = self.size;
        if buf.len() < n {
            return;
        }
        let mut guard = crate::console::lock(&self.scratch);
        let (re, im) = &mut *guard;
        for (i, c) in buf[..n].iter().enumerate() {
            re[i] = c.re;
            im[i] = c.im;
        }
        if self.inverse {
            self.plan.inverse(re, im);
        } else {
            self.plan.forward(re, im);
        }
        for (i, c) in buf[..n].iter_mut().enumerate() {
            *c = Complex::new(re[i], im[i]);
        }
    }

    /// The transform size.
    pub fn len(&self) -> usize {
        self.size
    }
}

/// Two real signals carried by one transform (the first in the real part, the second in the
/// imaginary part): bin `k` of each, taken apart by symmetry. `z` is the whole transform.
#[inline]
pub fn unpack_pair(z: &[Complex<f32>], k: usize) -> (Complex<f32>, Complex<f32>) {
    let n = z.len();
    let zk = z[k];
    let zc = z[(n - k) % n].conj();
    ((zk + zc) * 0.5, (zk - zc) * Complex::new(0.0, -0.5))
}

/// The correlation of two real signals for every lag, from their one shared transform (see
/// [`unpack_pair`]): bin `k` of `conj(A) · B`, which transforms back to `Σ a[i] · b[i + lag]`.
/// Written into `out`, kept by its caller, so nothing is allocated while playing.
pub fn cross_spectrum_into(z: &[Complex<f32>], out: &mut Vec<Complex<f32>>) {
    out.clear();
    out.extend((0..z.len()).map(|k| {
        let (a, b) = unpack_pair(z, k);
        a.conj() * b
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same transforms as rustfft, the FFT AudioCraft used before, at every size the app asks
    /// for: forward and inverse, within float rounding.
    #[test]
    fn transforms_match_the_fft_used_before() {
        let mut planner = rustfft::FftPlanner::<f32>::new();
        let mut seed = 0x2545_F491u32;
        for bits in 8..=15 {
            let n = 1usize << bits;
            let input: Vec<Complex<f32>> = (0..n)
                .map(|i| {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    let noise = seed as f32 / u32::MAX as f32 - 0.5;
                    Complex::new((i as f32 * 0.07).sin() + noise, if i % 3 == 0 { 0.25 } else { 0.0 })
                })
                .collect();
            for inverse in [false, true] {
                let (mut ours, mut theirs) = (input.clone(), input.clone());
                if inverse {
                    super::inverse(n).process(&mut ours);
                    planner.plan_fft_inverse(n).process(&mut theirs);
                } else {
                    super::forward(n).process(&mut ours);
                    planner.plan_fft_forward(n).process(&mut theirs);
                }
                let peak = theirs.iter().fold(0f32, |m, c| m.max(c.norm()));
                let worst = ours.iter().zip(&theirs).fold(0f32, |m, (a, b)| m.max((a - b).norm()));
                assert!(worst <= peak * 1e-5 + 1e-4, "n {n} inverse {inverse}: {worst} of {peak}");
            }
        }
    }
}
