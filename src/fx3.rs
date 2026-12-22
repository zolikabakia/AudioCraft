//! Loudness metering (Loudness Meter, Loudness Radar Meter) and Automatic Pitch Correction.

use crate::dsp::Processor;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

fn store(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed);
}

fn load(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

/// One meter's readings, written by its processor while it plays and read by its window: each
/// instance has its own, so two meters (or an offline render's copy: Apply, Export, a bounce)
/// never show each other's values (REVIEW item 130).
pub struct Readings {
    m: AtomicU32,
    s: AtomicU32,
    i: AtomicU32,
    pk: AtomicU32,
    cents: AtomicU32,
    /// The `reset_loudness` count these readings were measured under.
    era: AtomicU64,
}

impl Readings {
    fn new() -> std::sync::Arc<Readings> {
        let quiet = (-100.0f32).to_bits();
        std::sync::Arc::new(Readings {
            m: AtomicU32::new(quiet),
            s: AtomicU32::new(quiet),
            i: AtomicU32::new(quiet),
            pk: AtomicU32::new(quiet),
            cents: AtomicU32::new(0),
            era: AtomicU64::new(RESET.load(Ordering::Relaxed)),
        })
    }

    /// (momentary, short-term, integrated, peak); all quiet after a `reset_loudness` until the
    /// meter measures again.
    pub fn loudness(&self) -> (f32, f32, f32, f32) {
        if self.era.load(Ordering::Relaxed) != RESET.load(Ordering::Relaxed) {
            return (-100.0, -100.0, -100.0, -100.0);
        }
        (load(&self.m), load(&self.s), load(&self.i), load(&self.pk))
    }

    pub fn cents(&self) -> f32 {
        load(&self.cents)
    }
}

/// How many times the loudness readings were cleared (`reset_loudness`).
static RESET: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// The readings of the meter whose window is being drawn (`show_readings`).
    static SHOWN: std::cell::RefCell<Option<std::sync::Arc<Readings>>> = const { std::cell::RefCell::new(None) };
}

/// The playing instance whose readings the effect window drawn next shows (None: none plays).
pub fn show_readings(r: Option<std::sync::Arc<Readings>>) {
    SHOWN.with(|s| *s.borrow_mut() = r);
}

/// The readings of a playing Loudness Meter or Automatic Pitch Correction.
/// Whether effect `e`'s processor has readings to show (the Loudness Meters, Automatic Pitch
/// Correction): only their windows look up the playing instance (ISSUES #364).
pub fn has_readings(e: &crate::dsp::Effect) -> bool {
    matches!(e, crate::dsp::Effect::LoudnessMeter { .. } | crate::dsp::Effect::AutoPitch { .. })
}

pub fn readings_of(p: &dyn Processor) -> Option<std::sync::Arc<Readings>> {
    let any = p.as_any();
    any.downcast_ref::<LoudnessMeter>()
        .map(|m| m.out.clone())
        .or_else(|| any.downcast_ref::<AutoPitch>().map(|a| a.out.clone()))
}

impl LoudnessMeter {
    /// This meter's own readings (for tests).
    #[cfg(test)]
    pub fn readings(&self) -> std::sync::Arc<Readings> {
        self.out.clone()
    }
}

/// (momentary, short-term, integrated, peak) of the meter whose window is drawn.
pub fn loudness_readings() -> (f32, f32, f32, f32) {
    SHOWN.with(|s| s.borrow().as_ref().map(|r| r.loudness())).unwrap_or((-100.0, -100.0, -100.0, -100.0))
}

/// Clear held loudness and peak readings when playback starts on a new source: every meter
/// starts measuring afresh.
pub fn reset_loudness() {
    RESET.fetch_add(1, Ordering::Relaxed);
}

/// The correction of the Automatic Pitch Correction whose window is drawn, in cents.
pub fn pitch_correction_cents() -> f32 {
    SHOWN.with(|s| s.borrow().as_ref().map(|r| r.cents())).unwrap_or(0.0)
}

/// Passes audio through unchanged and measures its loudness (K-weighting approximated by a
/// high-pass at 60 Hz and a +4 dB shelf above 2 kHz; 400 ms momentary, 3 s short-term windows,
/// integrated loudness over 400 ms blocks with 75 % overlap, gated at -70 LUFS and 10 LU below,
/// as BS.1770 does). Its peak is the sample peak (no oversampling).
pub struct LoudnessMeter {
    rate: f32,
    hp: Vec<(f32, f32)>,
    sh: Vec<(f32, f32)>,
    m: f64,
    s: f64,
    sum: f64,
    blocks: u64,
    acc: f64,
    acc_n: usize,
    pk: f32,
    /// The last four 100 ms parts: a 400 ms gating block every 100 ms (75 % overlap, BS.1770).
    sub: [f64; 4],
    sub_n: u64,
    /// Gating blocks by loudness, 0.1 LU bins from -70 LUFS up (energy sum, count): the
    /// relative gate is worked out from them without keeping every block (REVIEW item 255).
    hist: Box<[(f64, u32)]>,
    /// Its readings, and the `reset_loudness` count it measures under.
    out: std::sync::Arc<Readings>,
    seen: u64,
}

/// Bins of the integrated-loudness histogram: 0.1 LU each, -70 to +10 LUFS.
const HIST_BINS: usize = 800;

fn lufs_of(ms: f64) -> f32 {
    if ms > 1e-12 {
        (-0.691 + 10.0 * ms.log10()) as f32
    } else {
        -100.0
    }
}

/// Integrated loudness from a histogram of gating blocks: the absolute gate (-70 LUFS, the bins'
/// floor), then the relative gate 10 LU below the loudness of what passed it.
fn integrated(hist: &[(f64, u32)]) -> f32 {
    let (sum, n) = hist.iter().fold((0.0, 0u64), |(s, n), b| (s + b.0, n + u64::from(b.1)));
    if n == 0 {
        return -100.0;
    }
    let gate = lufs_of(sum / n as f64) - 10.0;
    let from = (((gate + 70.0) * 10.0).floor().max(0.0) as usize).min(hist.len());
    let (s2, n2) = hist[from..].iter().fold((0.0, 0u64), |(s, n), b| (s + b.0, n + u64::from(b.1)));
    if n2 == 0 { -100.0 } else { lufs_of(s2 / n2 as f64) }
}

impl LoudnessMeter {
    pub fn new(rate: f32) -> Self {
        LoudnessMeter {
            rate: rate.max(1.0),
            hp: vec![],
            sh: vec![],
            m: 0.0,
            s: 0.0,
            sum: 0.0,
            blocks: 0,
            acc: 0.0,
            acc_n: 0,
            pk: 0.0,
            sub: [0.0; 4],
            sub_n: 0,
            hist: vec![(0.0, 0); HIST_BINS].into_boxed_slice(),
            out: Readings::new(),
            seen: RESET.load(Ordering::Relaxed),
        }
    }
}

impl Processor for LoudnessMeter {
    fn prepare(&mut self, channels: usize) {
        if self.hp.len() < channels {
            self.hp.resize(channels, (0.0, 0.0));
            self.sh.resize(channels, (0.0, 0.0));
        }
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        // cleared (a new file): measure afresh
        let era = RESET.load(Ordering::Relaxed);
        if era != self.seen {
            self.seen = era;
            (self.m, self.s, self.sum, self.blocks, self.acc, self.acc_n, self.pk) = (0.0, 0.0, 0.0, 0, 0.0, 0, 0.0);
            self.sub = [0.0; 4];
            self.sub_n = 0;
            self.hist.iter_mut().for_each(|b| *b = (0.0, 0));
        }
        let nch = buf.len();
        self.hp.resize(nch, (0.0, 0.0));
        self.sh.resize(nch, (0.0, 0.0));
        let n = buf.first().map(|c| c.len()).unwrap_or(0);
        let a_hp = (-2.0 * std::f32::consts::PI * 60.0 / self.rate).exp();
        let a_sh = (-2.0 * std::f32::consts::PI * 2000.0 / self.rate).exp();
        let km = (-1.0 / (0.4 * self.rate as f64)).exp();
        let ks = (-1.0 / (3.0 * self.rate as f64)).exp();
        let block = (self.rate as usize / 10).max(1);
        for i in 0..n {
            let mut e = 0.0f64;
            for (c, ch) in buf.iter().enumerate() {
                let x = ch[i];
                self.pk = self.pk.max(x.abs());
                // one-pole high-pass, then a gentle high shelf
                let (px, py) = self.hp[c];
                let y = a_hp * (py + x - px);
                self.hp[c] = (x, y);
                let (lp, _) = self.sh[c];
                let low = lp + (1.0 - a_sh) * (y - lp);
                self.sh[c] = (low, 0.0);
                let z = y + 0.585 * (y - low);
                e += (z as f64) * (z as f64);
            }
            self.m = km * self.m + (1.0 - km) * e;
            self.s = ks * self.s + (1.0 - ks) * e;
            self.acc += e;
            self.acc_n += 1;
            if self.acc_n >= block {
                // a 400 ms block every 100 ms, gated at -70 LUFS into the histogram
                self.sub[(self.sub_n % 4) as usize] = self.acc / self.acc_n as f64;
                self.sub_n += 1;
                if self.sub_n >= 4 {
                    let ms = self.sub.iter().sum::<f64>() / 4.0;
                    let l = lufs_of(ms);
                    if l >= -70.0 {
                        let bin = (((l + 70.0) * 10.0) as usize).min(HIST_BINS - 1);
                        self.hist[bin].0 += ms;
                        self.hist[bin].1 += 1;
                        self.sum += ms;
                        self.blocks += 1;
                    }
                }
                self.acc = 0.0;
                self.acc_n = 0;
            }
        }
        store(&self.out.m, lufs_of(self.m));
        store(&self.out.s, lufs_of(self.s));
        store(&self.out.i, integrated(&self.hist));
        store(&self.out.pk, crate::audio::db(self.pk));
        self.out.era.store(self.seen, Ordering::Relaxed);
        // the held peak falls by time, about 6 dB a second, whatever the buffer size
        self.pk *= 0.5f32.powf(n as f32 / self.rate);
    }
}

/// The sum of `(a[i] - b[i])²`, in eight running sums (so it runs on vector registers).
fn sq_diff(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len().min(b.len());
    let (a, b) = (&a[..n], &b[..n]);
    let mut acc = [0.0f32; 8];
    let ((ac, ar), (bc, br)) = (a.as_chunks::<8>(), b.as_chunks::<8>());
    for (x, y) in ac.iter().zip(bc) {
        for k in 0..8 {
            let e = x[k] - y[k];
            acc[k] += e * e;
        }
    }
    let mut s: f32 = acc.iter().sum();
    for (x, y) in ar.iter().zip(br) {
        let e = x - y;
        s += e * e;
    }
    s
}

/// The sum of `a[i] * b[i]`, in eight running sums (so it runs on vector registers).
fn dot8(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len().min(b.len());
    let (a, b) = (&a[..n], &b[..n]);
    let mut acc = [0.0f32; 8];
    let ((ac, ar), (bc, br)) = (a.as_chunks::<8>(), b.as_chunks::<8>());
    for (x, y) in ac.iter().zip(bc) {
        for k in 0..8 {
            acc[k] += x[k] * y[k];
        }
    }
    let mut s: f32 = acc.iter().sum();
    for (x, y) in ar.iter().zip(br) {
        s += x * y;
    }
    s
}

/// The difference function of pitch search: `d[lag]` = the sum over `i < w` of
/// `(x[i] - x[i + lag])²`, for every lag up to `max_lag` (`x` holds `w + max_lag` samples or
/// more). Worked out as the two stretches' energies less twice their correlation, the
/// correlation for every lag at once through one transform and one back (it took `w` steps for
/// each of hundreds of lags).
#[cfg(test)]
pub fn difference_fn(x: &[f32], w: usize, max_lag: usize, plans: &(std::sync::Arc<crate::fft::Fft>, std::sync::Arc<crate::fft::Fft>)) -> Vec<f32> {
    let mut s = DiffScratch::default();
    difference_into(x, w, max_lag, plans, &mut s);
    s.d
}

/// The working buffers of `difference_fn`, kept by the playing pitch correction so each hop
/// allocates nothing (REVIEW item 38).
#[derive(Default)]
pub struct DiffScratch {
    pub d: Vec<f32>,
    z: Vec<num_complex::Complex<f32>>,
    c: Vec<num_complex::Complex<f32>>,
    total: Vec<f64>,
}

/// `difference_fn` into `s.d`.
pub fn difference_into(x: &[f32], w: usize, max_lag: usize, plans: &(std::sync::Arc<crate::fft::Fft>, std::sync::Arc<crate::fft::Fft>), s: &mut DiffScratch) {
    use num_complex::Complex;
    let span = w + max_lag;
    let size = plans.0.len();
    s.d.clear();
    s.d.resize(max_lag + 1, 0.0);
    if x.len() < span || size < span || plans.1.len() != size {
        for (lag, dv) in s.d.iter_mut().enumerate().skip(1) {
            if lag + w <= x.len() {
                *dv = sq_diff(&x[..w], &x[lag..lag + w]);
            }
        }
        return;
    }
    // the first stretch in the real part, the whole span in the imaginary part
    s.z.clear();
    s.z.resize(size, Complex::new(0.0f32, 0.0));
    for (i, v) in x[..w].iter().enumerate() {
        s.z[i].re = *v;
    }
    for (i, v) in x[..span].iter().enumerate() {
        s.z[i].im = *v;
    }
    plans.0.process(&mut s.z);
    crate::fft::cross_spectrum_into(&s.z, &mut s.c);
    plans.1.process(&mut s.c);
    // the energies of x[lag .. lag + w], from running totals
    s.total.clear();
    s.total.resize(span + 1, 0.0);
    for (i, v) in x[..span].iter().enumerate() {
        s.total[i + 1] = s.total[i] + (*v as f64) * (*v as f64);
    }
    let e0 = s.total[w];
    for (lag, dv) in s.d.iter_mut().enumerate().skip(1) {
        let corr = s.c[lag].re as f64 / size as f64;
        let el = s.total[lag + w] - s.total[lag];
        *dv = (e0 + el - 2.0 * corr).max(0.0) as f32;
    }
}

/// Frames in Automatic Pitch Correction's delay line.
const AUTO_PITCH_LINE: usize = 2048;

/// Automatic pitch correction: finds the pitch of the sound, picks the nearest note of the
/// chosen scale and key, and moves the pitch towards it at the attack speed.
pub struct AutoPitch {
    rate: f32,
    scale: u8,
    key: u8,
    attack: f32,
    sensitivity: f32,
    ref_ch: u8,
    a4: f32,
    win: usize,
    hist: Vec<f32>,
    cents: f32,
    target: f32,
    // pitch shifter: a delay line read by two heads that fade in and out
    line: Vec<Vec<f32>>,
    pos: usize,
    phase: f32,
    since: usize,
    /// The transforms of the pitch search (one size, made once).
    plans: (std::sync::Arc<crate::fft::Fft>, std::sync::Arc<crate::fft::Fft>),
    /// Its correction, for its window (REVIEW item 130).
    out: std::sync::Arc<Readings>,
    /// The pitch search's buffers, kept between hops (REVIEW item 38).
    scratch: DiffScratch,
}

impl AutoPitch {
    #[allow(clippy::too_many_arguments)] // the effect's settings, as stored
    pub fn new(
        rate: f32,
        scale: u8,
        key: u8,
        attack: f32,
        sensitivity: f32,
        ref_ch: u8,
        fft: u32,
        a4: f32,
    ) -> Self {
        AutoPitch {
            rate: rate.max(1.0),
            scale,
            key: key % 12,
            attack: attack.clamp(1.0, 10.0),
            sensitivity: sensitivity.clamp(0.0, 200.0),
            ref_ch,
            a4: a4.clamp(410.0, 470.0),
            win: (fft as usize).clamp(512, 8192),
            plans: {
                let size = (fft as usize).clamp(512, 8192).next_power_of_two();
                (crate::fft::forward(size), crate::fft::inverse(size))
            },
            hist: vec![],
            cents: 0.0,
            target: 0.0,
            line: vec![],
            pos: 0,
            phase: 0.0,
            since: 0,
            out: Readings::new(),
            scratch: DiffScratch::default(),
        }
    }

    /// Pitch of the last `win` samples in Hz (difference-function method), if clear enough.
    fn detect(&mut self) -> Option<f32> {
        let x = &self.hist;
        let n = x.len();
        if n < self.win {
            return None;
        }
        let x = &x[n - self.win..];
        let rms = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        if rms < 0.003 {
            return None;
        }
        let min_lag = (self.rate / 1000.0) as usize;
        let max_lag = ((self.rate / 60.0) as usize).min(self.win / 2);
        let w = self.win / 2;
        difference_into(x, w, max_lag, &self.plans, &mut self.scratch);
        let d = &self.scratch.d;
        // cumulative mean normalised difference
        let mut run = 0.0;
        let mut best: Option<usize> = None;
        let thr = 0.05 + 0.4 * (self.sensitivity / 200.0);
        for lag in 1..=max_lag {
            run += d[lag];
            let nd = if run > 0.0 {
                d[lag] * lag as f32 / run
            } else {
                1.0
            };
            if lag >= min_lag && nd < thr {
                // walk to the local minimum
                let mut l = lag;
                while l < max_lag && d[l + 1] < d[l] {
                    l += 1;
                }
                best = Some(l);
                break;
            }
        }
        best.map(|l| self.rate / l as f32)
    }

    /// Correction in cents that brings `hz` to the nearest note of the scale.
    pub fn correction(&self, hz: f32) -> f32 {
        let midi = 69.0 + 12.0 * (hz / self.a4).log2();
        let allowed: &[u8] = match self.scale {
            0 => &[0, 2, 4, 5, 7, 9, 11],
            1 => &[0, 2, 3, 5, 7, 8, 10],
            _ => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        };
        let base = midi.floor() as i32;
        let mut best = f32::MAX;
        for cand in (base - 2)..=(base + 2) {
            let pc = (cand - self.key as i32).rem_euclid(12) as u8;
            if allowed.contains(&pc) {
                let diff = cand as f32 - midi;
                if diff.abs() < best.abs() {
                    best = diff;
                }
            }
        }
        if best == f32::MAX { 0.0 } else { best * 100.0 }
    }
}

impl Processor for AutoPitch {
    fn prepare(&mut self, channels: usize) {
        if self.line.len() != channels {
            self.line = vec![vec![0.0; AUTO_PITCH_LINE]; channels];
        }
        // the history the search reads (two windows and a block) and the search's own
        // buffers, made by one search over silence here
        self.hist.reserve(self.win * 2 + 8192);
        let max_lag = ((self.rate / 60.0) as usize).min(self.win / 2);
        let zeros = vec![0.0f32; self.win];
        difference_into(&zeros, self.win / 2, max_lag, &self.plans, &mut self.scratch);
    }
    /// The read heads sit half the delay line back (REVIEW item 242); the line is made on
    /// the first block, so its fixed size is used.
    fn latency(&self) -> usize {
        AUTO_PITCH_LINE / 2
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let nch = buf.len();
        if nch == 0 {
            return;
        }
        let n = buf[0].len();
        let size = AUTO_PITCH_LINE;
        if self.line.len() != nch {
            self.prepare(nch);
        }
        let hop = self.win / 4;
        // attack: 1 slow .. 10 fast
        let k = 0.0005 * self.attack * self.attack;
        // the pitch ratio is worked out again only when the correction has moved
        let mut ratio_at = f32::NAN;
        let mut ratio = 1.0f32;
        for i in 0..n {
            let r = match (self.ref_ch, nch) {
                (1, 2..) => buf[1][i],
                (0, _) => buf[0][i],
                _ => buf.iter().map(|c| c[i]).sum::<f32>() / nch as f32,
            };
            self.hist.push(r);
            self.since += 1;
            if self.since >= hop {
                self.since = 0;
                self.target = match self.detect() {
                    Some(hz) => self.correction(hz),
                    None => 0.0,
                };
                let keep = self.win * 2;
                if self.hist.len() > keep {
                    let cut = self.hist.len() - keep;
                    self.hist.drain(..cut);
                }
            }
            self.cents += (self.target - self.cents) * k;
            if (self.cents - ratio_at).abs().partial_cmp(&0.01) != Some(std::cmp::Ordering::Less) {
                ratio = 2f32.powf(self.cents / 1200.0);
                ratio_at = self.cents;
            }
            // two read heads half a window apart, each faded by a sine window; the second
            // head's gain, sin² of the angle a quarter turn on, is the first one's cos²
            self.phase = (self.phase + (1.0 - ratio) / size as f32).rem_euclid(1.0);
            let p2 = (self.phase + 0.5).rem_euclid(1.0);
            let g1 = (std::f32::consts::PI * self.phase).sin().powi(2);
            let g2 = 1.0 - g1;
            for (c, ch) in buf.iter_mut().enumerate().take(nch) {
                self.line[c][self.pos] = ch[i];
                let read = |ph: f32, line: &Vec<f32>| {
                    let d = ph * (size as f32 - 2.0) + 1.0;
                    let rp = (self.pos as f32 - d).rem_euclid(size as f32);
                    let a = rp.floor() as usize % size;
                    let b = (a + 1) % size;
                    let f = rp - rp.floor();
                    line[a] * (1.0 - f) + line[b] * f
                };
                ch[i] = g1 * read(self.phase, &self.line[c]) + g2 * read(p2, &self.line[c]);
            }
            self.pos = (self.pos + 1) % size;
        }
        store(&self.out.cents, self.cents);
    }
}

/// Pitch (Hz) of a short stretch of sound, or None when it has no clear pitch. `sensitivity`
/// 0..200: higher accepts less clear pitches. Range about 50 Hz .. 1.5 kHz.
pub fn detect_pitch(x: &[f32], rate: f32, sensitivity: f32) -> Option<f32> {
    let n = x.len();
    if n < 64 || rate <= 0.0 {
        return None;
    }
    let rms = (x.iter().map(|v| v * v).sum::<f32>() / n as f32).sqrt();
    if rms < 0.003 {
        return None;
    }
    let min_lag = ((rate / 1500.0) as usize).max(2);
    let max_lag = ((rate / 50.0) as usize).min(n / 2);
    if max_lag <= min_lag {
        return None;
    }
    let w = n - max_lag;
    let mut d = vec![0.0f32; max_lag + 1];
    for (lag, dv) in d.iter_mut().enumerate().skip(1) {
        *dv = sq_diff(&x[..w], &x[lag..lag + w]);
    }
    let thr = 0.05 + 0.4 * (sensitivity.clamp(0.0, 200.0) / 200.0);
    let mut run = 0.0;
    for lag in 1..=max_lag {
        run += d[lag];
        let nd = if run > 0.0 {
            d[lag] * lag as f32 / run
        } else {
            1.0
        };
        if lag >= min_lag && nd < thr {
            let mut l = lag;
            while l < max_lag && d[l + 1] < d[l] {
                l += 1;
            }
            // parabolic interpolation around the minimum
            let (a, b, c) = (d[l - 1], d[l], d[(l + 1).min(max_lag)]);
            let den = a - 2.0 * b + c;
            let off = if den.abs() > 1e-12 {
                0.5 * (a - c) / den
            } else {
                0.0
            };
            return Some(rate / (l as f32 + off.clamp(-0.5, 0.5)));
        }
    }
    None
}

/// Graphic Phase Shifter: turns the phase of each frequency by the curve's angle (short-time
/// Fourier transform, 75% overlap; latency one FFT frame).
pub struct PhaseCurve {
    n: usize,
    hop: usize,
    rot: Vec<num_complex::Complex<f32>>,
    channel: u8,
    win: Vec<f32>,
    inp: Vec<Vec<f32>>,
    outq: Vec<std::collections::VecDeque<f32>>,
    acc: Vec<Vec<f32>>,
    fwd: std::sync::Arc<crate::fft::Fft>,
    inv: std::sync::Arc<crate::fft::Fft>,
    points: Vec<(f32, f32)>,
    rate_set: f32,
    /// A frame's spectrum, kept between frames (a new one each frame allocated on the audio
    /// thread; REVIEW item 38).
    fr: Vec<num_complex::Complex<f32>>,
}

impl PhaseCurve {
    pub fn new(points: Vec<(f32, f32)>, channel: u8, fft: u32) -> Self {
        let n = (fft as usize).clamp(256, 16384).next_power_of_two();
        let win = (0..n)
            .map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / n as f32).cos())
            .collect();
        PhaseCurve {
            n,
            hop: n / 4,
            rot: vec![],
            channel,
            win,
            inp: vec![],
            outq: vec![],
            acc: vec![],
            fwd: crate::fft::forward(n),
            inv: crate::fft::inverse(n),
            points,
            rate_set: 0.0,
            fr: vec![],
        }
    }

    /// The angle (degrees) the curve gives frequency `f` (straight lines between points).
    pub fn angle_at(points: &[(f32, f32)], f: f32) -> f32 {
        match points.len() {
            0 => 0.0,
            1 => points[0].1,
            _ => {
                if f <= points[0].0 {
                    return points[0].1;
                }
                for w in points.windows(2) {
                    if f <= w[1].0 {
                        let t = (f.max(1.0).ln() - w[0].0.max(1.0).ln())
                            / (w[1].0.max(1.0).ln() - w[0].0.max(1.0).ln()).max(1e-6);
                        return w[0].1 + (w[1].1 - w[0].1) * t.clamp(0.0, 1.0);
                    }
                }
                points[points.len() - 1].1
            }
        }
    }

    /// Both channels of a stereo buffer through one transform per frame.
    fn process_pair(&mut self, buf: &mut [Vec<f32>], len: usize) {
        use num_complex::Complex;
        let n = self.n;
        let [l, r, ..] = buf else { return };
        for (x0, x1) in l.iter_mut().zip(r.iter_mut()).take(len) {
            self.inp[0].push(*x0);
            self.inp[1].push(*x1);
            if self.inp[0].len() == n {
                let mut fr = std::mem::take(&mut self.fr);
                fr.clear();
                fr.extend((0..n).map(|k| Complex::new(self.inp[0][k] * self.win[k], self.inp[1][k] * self.win[k])));
                self.fwd.process(&mut fr);
                // the curve's turn for the positive frequencies, its mirror for the negative
                for j in 1..n / 2 {
                    fr[j] *= self.rot[j];
                    fr[n - j] *= self.rot[j].conj();
                }
                // DC and Nyquist of a real sound stay real: only the turn's real part counts
                // there (as it did taking the real part of one channel's result)
                fr[0] *= self.rot[0].re;
                fr[n / 2] *= self.rot[n / 2].re;
                self.inv.process(&mut fr);
                let scale = 1.0 / (n as f32 * 1.5);
                for c in 0..2 {
                    for ((acc, f), w) in self.acc[c].iter_mut().zip(&fr).zip(&self.win).take(n) {
                        let v = if c == 0 { f.re } else { f.im };
                        *acc += v * w * scale;
                    }
                    for k in 0..self.hop {
                        self.outq[c].push_back(self.acc[c][k]);
                    }
                    self.acc[c].drain(..self.hop);
                    self.acc[c].extend(std::iter::repeat_n(0.0, self.hop));
                    self.inp[c].drain(..self.hop);
                }
                self.fr = fr;
            }
            *x0 = self.outq[0].pop_front().unwrap_or(0.0);
            *x1 = self.outq[1].pop_front().unwrap_or(0.0);
        }
    }

    pub fn set_rate(&mut self, rate: f32) {
        if (self.rate_set - rate).abs() < 0.5 {
            return;
        }
        self.rate_set = rate;
        let n = self.n;
        self.rot = (0..=n / 2)
            .map(|j| {
                let f = j as f32 * rate / n as f32;
                let a = Self::angle_at(&self.points, f).to_radians();
                num_complex::Complex::new(a.cos(), a.sin())
            })
            .collect();
    }
}

impl PhaseCurve {
    /// The input, output queue and overlap-add buffers of `nch` channels, at the size they
    /// reach while playing (ISSUES.md #417).
    fn fit_channels(&mut self, nch: usize) {
        let n = self.n;
        self.inp = (0..nch).map(|_| Vec::with_capacity(n + 1)).collect();
        self.outq = (0..nch)
            .map(|_| {
                let mut q = std::collections::VecDeque::with_capacity(n + 8192);
                q.extend(std::iter::repeat_n(0.0, n));
                q
            })
            .collect();
        self.acc = (0..nch)
            .map(|_| {
                let mut a = Vec::with_capacity(n + self.hop);
                a.resize(n, 0.0);
                a
            })
            .collect();
        self.fr.reserve(n);
    }
}

impl Processor for PhaseCurve {
    fn prepare(&mut self, channels: usize) {
        if self.rate_set == 0.0 {
            self.set_rate(48000.0);
        }
        if self.inp.len() != channels {
            self.fit_channels(channels);
        }
    }
    fn latency(&self) -> usize {
        self.n
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        // the processor does not know the rate; 48 kHz is assumed for the curve's frequencies
        // until told otherwise (racks run at the output rate)
        if self.rate_set == 0.0 {
            self.set_rate(48000.0);
        }
        let nch = buf.len();
        let n = self.n;
        if self.inp.len() != nch {
            self.fit_channels(nch);
        }
        let len = buf.first().map(|c| c.len()).unwrap_or(0);
        if nch == 2 && self.channel == 0 && buf[1].len() == len && self.inp[0].len() == self.inp[1].len() {
            // both channels turned the same way: one transform carries both (the left in the
            // real part, the right in the imaginary part), since a curve that turns a real
            // sound's spectrum symmetrically keeps each part real
            self.process_pair(buf, len);
            return;
        }
        for (c, ch) in buf.iter_mut().enumerate().take(nch) {
            let active =
                self.channel == 0 || (self.channel == 1 && c == 0) || (self.channel == 2 && c == 1);
            for x in ch.iter_mut().take(len) {
                self.inp[c].push(*x);
                if self.inp[c].len() == n {
                    let mut fr = std::mem::take(&mut self.fr);
                    fr.clear();
                    fr.extend(self.inp[c].iter().zip(&self.win).map(|(x, w)| num_complex::Complex::new(x * w, 0.0)));
                    if active {
                        self.fwd.process(&mut fr);
                        for (f, r) in fr.iter_mut().zip(&self.rot).take(n / 2 + 1) {
                            *f *= *r;
                        }
                        for j in 1..n / 2 {
                            fr[n - j] = fr[j].conj();
                        }
                        self.inv.process(&mut fr);
                        for v in fr.iter_mut() {
                            *v /= n as f32;
                        }
                    }
                    // overlap-add with the synthesis window; hann^2 at 75% overlap sums to 1.5
                    for ((acc, f), w) in self.acc[c].iter_mut().zip(&fr).zip(&self.win).take(n) {
                        *acc += f.re * w / 1.5;
                    }
                    for k in 0..self.hop {
                        self.outq[c].push_back(self.acc[c][k]);
                    }
                    self.acc[c].drain(..self.hop);
                    self.acc[c].extend(std::iter::repeat_n(0.0, self.hop));
                    self.inp[c].drain(..self.hop);
                    self.fr = fr;
                }
                *x = self.outq[c].pop_front().unwrap_or(0.0);
            }
        }
    }
}

/// Automatic Phase Correction (as a rack effect): finds how far the right channel lags or
/// leads the left (cross-correlation over recent blocks) and delays the earlier one to match.
pub struct PhaseCorrection {
    max: usize,
    hist: [Vec<f32>; 2],
    lag: i64,
    /// Each channel's last `max + 1` samples (a ring written at `w`), read at its delay.
    ring: [Vec<f32>; 2],
    w: usize,
    /// Each channel's delay now, the one it fades from, and the samples of the fade left: a
    /// new lag crossfades instead of jumping (a jump clicked or dropped samples; REVIEW 247).
    delay: [usize; 2],
    from: [usize; 2],
    fade: usize,
    count: usize,
    /// The lag search's buffers and transforms, kept between searches (REVIEW item 38).
    lag_scratch: LagScratch,
}

/// The working buffers of `best_lag`: made every 4096 samples while playing, they allocated on
/// the audio thread (REVIEW item 38).
#[derive(Default)]
pub struct LagScratch {
    z: Vec<num_complex::Complex<f32>>,
    c: Vec<num_complex::Complex<f32>>,
    scores: Vec<f32>,
    plans: Option<(usize, std::sync::Arc<crate::fft::Fft>, std::sync::Arc<crate::fft::Fft>)>,
}

/// Samples a change of Phase Correction's delay fades over.
const PHASE_FADE: usize = 256;

impl PhaseCorrection {
    pub fn new(rate: f32, max_ms: f32) -> Self {
        let max = ((max_ms.clamp(0.1, 20.0) / 1000.0) * rate) as usize;
        let max = max.max(1);
        PhaseCorrection {
            max,
            hist: [vec![], vec![]],
            lag: 0,
            ring: [vec![0.0; max + 1], vec![0.0; max + 1]],
            w: 0,
            delay: [0, 0],
            from: [0, 0],
            fade: 0,
            count: 0,
            lag_scratch: LagScratch::default(),
        }
    }

    /// Lag (in samples) of the right channel behind the left that best lines them up.
    #[cfg(test)]
    pub fn best_lag(l: &[f32], r: &[f32], max: usize) -> i64 {
        Self::best_lag_with(l, r, max, &mut LagScratch::default())
    }

    /// `best_lag` with its buffers given (kept by the playing effect).
    pub fn best_lag_with(l: &[f32], r: &[f32], max: usize, sc: &mut LagScratch) -> i64 {
        let n = l.len().min(r.len());
        if n <= 2 * max {
            return 0;
        }
        let mut best = (0i64, f32::MIN);
        let a = &l[max..n - max];
        // every shift's score at once: the cross-correlation through one transform of both
        // channels (the left in the real part, the right in the imaginary part) and one back
        let size = n.next_power_of_two();
        sc.scores.clear();
        if 2 * max + 1 > 64 {
            use num_complex::Complex;
            if sc.plans.as_ref().is_none_or(|p| p.0 != size) {
                sc.plans = Some((size, crate::fft::forward(size), crate::fft::inverse(size)));
            }
            let Some((_, fwd, inv)) = sc.plans.as_ref() else { return 0 };
            sc.z.clear();
            sc.z.resize(size, Complex::new(0.0f32, 0.0));
            for (i, v) in a.iter().enumerate() {
                sc.z[i].re = *v;
            }
            for (i, v) in r[..n].iter().enumerate() {
                sc.z[i].im = *v;
            }
            fwd.process(&mut sc.z);
            crate::fft::cross_spectrum_into(&sc.z, &mut sc.c);
            inv.process(&mut sc.c);
            let c = &sc.c;
            sc.scores.extend((0..=2 * max).map(|m| c[m].re / size as f32));
        } else {
            sc.scores.extend((0..=2 * max).map(|m| dot8(a, &r[m..m + a.len()])));
        }
        let scores = &sc.scores;
        for lag in -(max as i64)..=(max as i64) {
            let s = scores[(max as i64 + lag) as usize];
            if s > best.1 {
                best = (lag, s);
            }
        }
        best.0
    }
}

impl Processor for PhaseCorrection {
    /// Its only setting is how far it searches: the same, nothing to take over, and what it
    /// learned and is fading through stays (replaced, it started over and made its buffers on
    /// the audio thread; ISSUES #800).
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        fresh.as_any().downcast_ref::<PhaseCorrection>().is_some_and(|f| f.max == self.max)
    }
    fn prepare(&mut self, _channels: usize) {
        // the history (8192 frames kept, a block on top) and the lag search's buffers, made
        // by one search over silence here (ISSUES.md #641)
        // the history at the length a search reads while playing (8192 frames, as silence), so
        // the transforms planned here are the ones playing uses: planned for another length,
        // the first search planned again on the audio thread (ISSUES #800)
        for h in self.hist.iter_mut() {
            h.reserve(8192 + 8192);
            h.clear();
            h.resize(8192, 0.0);
        }
        let z = vec![0.0f32; 8192];
        let _ = Self::best_lag_with(&z, &z, self.max, &mut self.lag_scratch);
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        if buf.len() < 2 {
            return;
        }
        let n = buf[0].len();
        for (hist, ch) in self.hist.iter_mut().zip(buf.iter()).take(2) {
            hist.extend_from_slice(ch);
            let keep = 8192;
            if hist.len() > keep {
                let cut = hist.len() - keep;
                hist.drain(..cut);
            }
        }
        self.count += n;
        if self.count >= 4096 {
            self.count = 0;
            self.lag = Self::best_lag_with(&self.hist[0], &self.hist[1], self.max, &mut self.lag_scratch);
        }
        // delay the channel that comes first by the lag
        let (lead, d) = if self.lag > 0 {
            (0usize, self.lag as usize)
        } else {
            (1usize, (-self.lag) as usize)
        };
        let d = d.min(self.max);
        let want = [if lead == 0 { d } else { 0 }, if lead == 1 { d } else { 0 }];
        if want != self.delay {
            self.from = self.delay;
            self.delay = want;
            self.fade = PHASE_FADE;
        }
        let len = self.max + 1;
        let (left, right) = buf.split_at_mut(1);
        for (l, r) in left[0].iter_mut().zip(right[0].iter_mut()) {
            let g = 1.0 - self.fade as f32 / PHASE_FADE as f32;
            for (c, s) in [l, r].into_iter().enumerate() {
                let ring = &mut self.ring[c];
                ring[self.w] = *s;
                let at = |dl: usize| ring[(self.w + len - dl.min(len - 1)) % len];
                *s = if self.fade > 0 { at(self.from[c]) * (1.0 - g) + at(self.delay[c]) * g } else { at(self.delay[c]) };
            }
            self.w = (self.w + 1) % len;
            self.fade = self.fade.saturating_sub(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::{self, Wave};

    /// REVIEW item 247: a new lag fades in; the output never jumps more than the input does.
    #[test]
    fn phase_correction_fades_between_delays() {
        let rate = 48000.0;
        let mut pc = PhaseCorrection::new(rate, 5.0);
        let tone = |i: usize| (i as f32 * std::f32::consts::TAU * 1000.0 / rate).sin() * 0.5;
        let biggest_in = (1..4096).map(|i| (tone(i) - tone(i - 1)).abs()).fold(0.0f32, f32::max);
        let mut prev: Option<f32> = None;
        let mut t = 0usize;
        for lag in [0i64, 37, 36, -12, 0] {
            for _ in 0..6 {
                pc.lag = lag;
                pc.count = 0;
                let mut b = vec![(t..t + 512).map(tone).collect::<Vec<f32>>(), (t..t + 512).map(tone).collect()];
                pc.process(&mut b);
                for v in &b[0] {
                    if let Some(p) = prev {
                        assert!((v - p).abs() <= biggest_in * 1.05 + 1e-6, "a jump of {} at lag {lag}", (v - p).abs());
                    }
                    prev = Some(*v);
                }
                t += 512;
            }
        }
    }

    #[test]
    fn pitch_correction_finds_the_nearest_scale_note() {
        let p = AutoPitch::new(48000.0, 2, 0, 5.0, 100.0, 2, 2048, 440.0);
        // 450 Hz is about +39 cents over A4: pulled down
        let c = p.correction(450.0);
        assert!(c < -30.0 && c > -45.0, "{c}");
        assert!(p.correction(440.0).abs() < 0.5);
        // C major has no C#: 277 Hz (C#4) goes to C or D
        let maj = AutoPitch::new(48000.0, 0, 0, 5.0, 100.0, 2, 2048, 440.0);
        assert!(maj.correction(277.18).abs() > 90.0);
    }

    #[test]
    fn auto_pitch_detects_and_keeps_level() {
        let d = dsp::gen_tone(48000, 1, 1.0, 452.0, Wave::Sine, -12.0);
        let mut p = AutoPitch::new(48000.0, 2, 0, 10.0, 100.0, 0, 2048, 440.0);
        let mut buf = vec![d.ch[0].clone()];
        p.process(&mut buf);
        assert!(p.detect().map(|f| (f - 452.0).abs() < 5.0).unwrap_or(false));
        assert!(p.cents < -10.0, "moving towards A4: {}", p.cents);
        let rms = (buf[0][24000..].iter().map(|v| v * v).sum::<f32>() / 24000.0).sqrt();
        assert!(rms > 0.1, "{rms}");
    }

    #[test]
    fn loudness_meter_reads_a_tone() {
        let d = dsp::gen_tone(48000, 2, 1.0, 1000.0, Wave::Sine, -20.0);
        let mut m = LoudnessMeter::new(48000.0);
        let mut buf = d.ch.clone();
        m.process(&mut buf);
        assert_eq!(buf, d.ch);
        let (mo, _, i, pk) = m.out.loudness();
        assert!(
            mo > -30.0 && mo < -10.0 && i > -30.0 && pk > -21.0,
            "{mo} {i} {pk}"
        );
    }
}
