//! `audiocraft --stress [OUT]`: a stress test of recording, effects, automation and the
//! interface, beyond what the unit tests do, with no sound card: simulated devices drive the very
//! code the device callbacks run. Prints a table and writes `OUT.md` and `OUT.tsv` (as `--bench`
//! does). Big files go to `../AudioCraft-build/stress` (beside the project) or the temporary
//! folder, and are deleted after; it never asks for more than half the free memory.
//!
//! - Part A, recording: 64 channels at 192 kHz in 32-bit float through the input callbacks'
//!   code (`engine::main_input_block`, `extra_input_block`), the take's pool and its helper,
//!   `stop_recording`, `even_out` and `cut_lead`, each channel a coded signal so a dropped,
//!   repeated, swapped or shifted sample is found exactly; a stalled interface, a missing pool
//!   helper, several devices on their own clocks, long takes and saving them.
//! - Part B, effects and automation: every built-in effect's cost, a 64-track session with ten
//!   effects a track, every automatable parameter moved each block and in jumps, state kept
//!   across a change, what happens when a change can't be applied, and the rebuild path under
//!   load.
//! - Part C, the interface under load: every effect panel's sliders and switches while the
//!   sound plays, with Undo and Redo, and video playback while scrubbing, seeking and changing
//!   speed.

use crate::audio::AudioData;
use crate::dsp::{Effect, EffectSlot};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A row's verdict: as expected, a problem found, or a measurement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Ok,
    Problem,
    Info,
}

impl Verdict {
    fn word(self) -> &'static str {
        match self {
            Verdict::Ok => "ok",
            Verdict::Problem => "PROBLEM",
            Verdict::Info => "info",
        }
    }
}

/// One line of the results table.
#[derive(Clone, Debug)]
pub struct Row {
    pub part: &'static str,
    pub case: String,
    pub verdict: Verdict,
    pub result: String,
}

fn row(part: &'static str, case: impl Into<String>, verdict: Verdict, result: impl Into<String>) -> Row {
    Row { part, case: case.into(), verdict, result: result.into() }
}

/// How big the cases are: the full run (`full`) or the short one the unit tests run.
#[derive(Clone, Copy, Debug)]
pub struct Scale {
    pub channels: usize,
    pub rate: u32,
    /// Seconds of each real-time recording case.
    pub rt_secs: f64,
    /// The longest take measured (minutes; fewer when memory is short).
    pub long_max_min: f64,
    /// Save a take past 4 GB (RF64).
    pub rf64: bool,
    /// Seconds of audio for the other save formats.
    pub save_secs: f64,
    pub tracks: usize,
    pub chain: usize,
    /// Seconds of session audio rendered.
    pub session_secs: f64,
    /// Effects whose panels are driven (all when None).
    pub ui_effects: Option<usize>,
    /// Seconds of the long video clip, and the high-resolution clip's size and length.
    pub video_long_secs: f64,
    pub video_hd: (u32, u32, f64),
}

impl Scale {
    pub fn full() -> Scale {
        Scale {
            channels: 64,
            rate: 192_000,
            rt_secs: 10.0,
            long_max_min: 3.0,
            rf64: true,
            save_secs: 10.0,
            tracks: 64,
            chain: 10,
            session_secs: 2.0,
            ui_effects: None,
            video_long_secs: 600.0,
            video_hd: (1920, 1080, 10.0),
        }
    }

    #[cfg(test)]
    pub fn short() -> Scale {
        Scale {
            channels: 4,
            rate: 48_000,
            rt_secs: 0.3,
            long_max_min: 0.01,
            rf64: false,
            save_secs: 0.2,
            tracks: 2,
            chain: 3,
            session_secs: 0.1,
            ui_effects: Some(2),
            video_long_secs: 10.0,
            video_hd: (320, 180, 1.0),
        }
    }
}

// ------------------------------------------------------------------------------------------
// The coded signal: sample `n` of channel `c` is an exact 24-bit value naming both, so a sample
// out of place is found exactly (and survives a 24-bit file unchanged).

/// The coded sample `n` of channel `c` (`c` < 64): in [-0.5, 0.5), a multiple of 2^-23.
pub fn code(c: usize, n: u64) -> f32 {
    let k = (((n >> 16) & 1) << 22) | (((c as u64) & 63) << 16) | (n & 0xFFFF);
    (k as i64 - (1 << 22)) as f32 / 8_388_608.0
}

/// The channel and the low 17 bits of the sample number a coded sample names.
pub fn decode(v: f32) -> Option<(usize, u64)> {
    let k = (v as f64 * 8_388_608.0).round() as i64 + (1 << 22);
    if !(0..1 << 23).contains(&k) {
        return None;
    }
    let k = k as u64;
    Some((((k >> 16) & 63) as usize, (k & 0xFFFF) | (((k >> 22) & 1) << 16)))
}

/// What a check of a take against the coded signal found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Exactness {
    pub samples: usize,
    pub wrong: usize,
    pub silent: usize,
    pub dropped: usize,
    pub repeated: usize,
    pub swapped: usize,
    pub shifted: usize,
    pub first: Option<String>,
}

impl Exactness {
    pub fn exact(&self) -> bool {
        self.wrong == 0
    }

    fn text(&self) -> String {
        if self.exact() {
            return format!("{} samples bit-exact", self.samples);
        }
        format!(
            "{} of {} wrong (silence {}, dropped {}, repeated {}, swapped {}, shifted {}); first: {}",
            self.wrong,
            self.samples,
            self.silent,
            self.dropped,
            self.repeated,
            self.swapped,
            self.shifted,
            self.first.as_deref().unwrap_or("-")
        )
    }
}

/// Check channels `ch` against the code: channel `i` carries code channel `codes[i]`, its sample
/// `j` code sample `start + j`. `frames` samples a channel are checked (missing ones count).
pub fn check_take(ch: &[Vec<f32>], codes: &[usize], start: u64, frames: usize) -> Exactness {
    let mut e = Exactness::default();
    for (i, data) in ch.iter().enumerate() {
        let want_c = codes.get(i).copied().unwrap_or(i);
        for j in 0..frames {
            e.samples += 1;
            let n = start + j as u64;
            let Some(&v) = data.get(j) else {
                e.wrong += 1;
                e.silent += 1;
                continue;
            };
            if v.to_bits() == code(want_c, n).to_bits() {
                continue;
            }
            e.wrong += 1;
            let m = n & 0x1FFFF;
            let kind = if v == 0.0 {
                e.silent += 1;
                "silence"
            } else {
                match decode(v) {
                    Some((c, _)) if c != want_c => {
                        e.swapped += 1;
                        "from another channel"
                    }
                    Some((_, got)) if got == (m + 1) & 0x1FFFF => {
                        e.dropped += 1;
                        "one sample dropped"
                    }
                    Some((_, got)) if (got + 1) & 0x1FFFF == m => {
                        e.repeated += 1;
                        "a sample repeated"
                    }
                    _ => {
                        e.shifted += 1;
                        "shifted or changed"
                    }
                }
            };
            if e.first.is_none() {
                e.first = Some(format!("channel {i}, frame {j}: {kind}"));
            }
        }
    }
    e
}

// ------------------------------------------------------------------------------------------
// Timing statistics.

/// Callback durations (nanoseconds) against a deadline.
#[derive(Clone, Debug, Default)]
pub struct Timing {
    pub calls: usize,
    pub max_us: f64,
    pub p999_us: f64,
    pub mean_us: f64,
    pub over: usize,
    pub deadline_us: f64,
}

fn timing(ns: &mut [u32], deadline: Duration) -> Timing {
    if ns.is_empty() {
        return Timing::default();
    }
    let dl = deadline.as_nanos() as u32;
    let over = ns.iter().filter(|t| **t > dl).count();
    let mean = ns.iter().map(|t| *t as f64).sum::<f64>() / ns.len() as f64;
    ns.sort_unstable();
    let p = ns[((ns.len() as f64 * 0.999) as usize).min(ns.len() - 1)];
    Timing {
        calls: ns.len(),
        max_us: *ns.last().unwrap_or(&0) as f64 / 1e3,
        p999_us: p as f64 / 1e3,
        mean_us: mean / 1e3,
        over,
        deadline_us: deadline.as_secs_f64() * 1e6,
    }
}

impl Timing {
    fn text(&self) -> String {
        format!(
            "{} calls: mean {:.1} µs, 99.9% {:.1} µs, max {:.1} µs of {:.1} µs; {} over",
            self.calls, self.mean_us, self.p999_us, self.max_us, self.deadline_us, self.over
        )
    }
}

fn gb(b: f64) -> String {
    format!("{:.2} GB", b / 1_073_741_824.0)
}

// ------------------------------------------------------------------------------------------
// Part A: recording.

/// A simulated input device: its channels in the take (`first..first + chans`, code channels the
/// same), its clock against the nominal rate (1.0 exact), and whether it is the main device.
#[derive(Clone, Copy, Debug)]
pub struct SimDevice {
    pub first: usize,
    pub chans: usize,
    pub clock: f64,
    pub main: bool,
}

/// How a simulated recording runs.
#[derive(Clone, Debug)]
pub struct RecPlan {
    pub rate: u32,
    pub frames: usize,
    pub secs: f64,
    pub devices: Vec<SimDevice>,
    /// The pool helper `start_recording` spawns.
    pub helper: bool,
    /// The interface's own top-up each frame (about 60 a second).
    pub top_up: bool,
    /// The interface holds the engine's lock for this long, this far into the take.
    pub hold: Option<(f64, Duration)>,
    /// Output frames (at 48 kHz) the play position was held before it moved (`cut_lead`).
    pub lead_out_frames: usize,
}

/// What a simulated recording gave.
pub struct RecRun {
    pub take: Option<AudioData>,
    pub overrun_reported: bool,
    /// Per device: callback timing, allocations in its callbacks, frames it delivered.
    pub timing: Vec<Timing>,
    pub allocs: Vec<usize>,
    pub delivered: Vec<u64>,
    /// Blocks the simulated device itself delivered late (this computer's scheduling, not
    /// AudioCraft's work).
    pub late_deliveries: usize,
}

/// Record through the real path with simulated devices, in real time: each device thread
/// delivers its blocks on its own clock, by calling the code the device callback runs.
pub fn record(plan: &RecPlan) -> Result<RecRun, String> {
    let mut eng = crate::engine::Engine::new();
    let main_chans: usize = plan.devices.iter().filter(|d| d.main).map(|d| d.chans).sum();
    let extra: Vec<usize> = plan.devices.iter().filter(|d| !d.main).map(|d| d.chans).collect();
    eng.simulate_input(main_chans, &extra, plan.rate);
    eng.begin_take(plan.helper)?;
    let (shared, wake) = eng.shared_state();
    let stop = Arc::new(AtomicBool::new(false));
    let late = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut threads = Vec::new();
    let t0 = Instant::now() + Duration::from_millis(50);
    for d in plan.devices.clone() {
        let (shared, wake, stop, late) = (shared.clone(), wake.clone(), stop.clone(), late.clone());
        let (frames, rate, secs) = (plan.frames, plan.rate, plan.secs);
        threads.push(std::thread::Builder::new().name("stress-input".into()).spawn(move || {
            crate::engine::flush_denormals_to_zero();
            let dev_rate = rate as f64 * d.clock;
            let period = Duration::from_secs_f64(frames as f64 / dev_rate);
            let blocks = (secs * dev_rate / frames as f64) as usize;
            let mut ns: Vec<u32> = Vec::with_capacity(blocks + 1);
            let mut buf = vec![0.0f32; frames * d.chans];
            let mut owed = crate::engine::InputState::new(d.chans, dev_rate);
            let mut allocs = 0usize;
            let mut n: u64 = 0;
            for k in 0..blocks {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                for f in 0..frames {
                    for c in 0..d.chans {
                        buf[f * d.chans + c] = code(d.first + c, n + f as u64);
                    }
                }
                // each due time from the exact rate: a period rounded to whole nanoseconds and
                // multiplied ran the device 1-2 ppm off its stated clock
                let due = t0 + Duration::from_secs_f64(k as f64 * frames as f64 / dev_rate);
                let now = Instant::now();
                if now > due + period {
                    late.fetch_add(1, Ordering::Relaxed);
                }
                while Instant::now() < due {
                    std::hint::spin_loop();
                }
                let started = Instant::now();
                let ((), a) = crate::alloc_count::count(|| {
                    if d.main {
                        crate::engine::main_input_block(&shared, &buf, d.chans, dev_rate, &mut owed, 0, &wake);
                    } else {
                        crate::engine::extra_input_block(&shared, &buf, d.chans, dev_rate, d.first, &mut owed, 0);
                    }
                });
                ns.push(started.elapsed().as_nanos().min(u32::MAX as u128) as u32);
                allocs += a;
                n += frames as u64;
            }
            (ns, allocs, n, period)
        }).map_err(|e| e.to_string())?);
    }
    // the interface: tops the pool up each frame, and holds the lock once if asked
    let mut held = false;
    while t0.elapsed() < Duration::from_secs_f64(plan.secs) || Instant::now() < t0 {
        if let Some((at, len)) = plan.hold
            && !held
            && Instant::now() > t0
            && t0.elapsed().as_secs_f64() >= at
        {
            let g = eng.lock();
            std::thread::sleep(len);
            drop(g);
            held = true;
        }
        if plan.top_up {
            eng.top_up_recording();
        }
        std::thread::sleep(Duration::from_millis(16));
    }
    let mut timing_out = Vec::new();
    let mut allocs_out = Vec::new();
    let mut delivered = Vec::new();
    for t in threads {
        let (mut ns, a, n, period) = t.join().map_err(|_| "a simulated device panicked".to_string())?;
        stop.store(true, Ordering::Relaxed);
        timing_out.push(timing(&mut ns, period));
        allocs_out.push(a);
        delivered.push(n);
    }
    if plan.lead_out_frames > 0 {
        eng.simulate_wait(plan.lead_out_frames, 48_000);
    }
    let take = eng.stop_recording();
    let overrun_reported = eng.lock().rec_overrun;
    Ok(RecRun { take, overrun_reported, timing: timing_out, allocs: allocs_out, delivered, late_deliveries: late.load(Ordering::Relaxed) })
}

fn main_device(chans: usize) -> SimDevice {
    SimDevice { first: 0, chans, clock: 1.0, main: true }
}

/// A1: every channel at the smallest buffers, timed and checked sample by sample.
pub fn part_a_realtime(sc: &Scale) -> Vec<Row> {
    let mut rows = Vec::new();
    for frames in [32usize, 64] {
        let lead = 4800;
        let plan = RecPlan {
            rate: sc.rate,
            frames,
            secs: sc.rt_secs,
            devices: vec![main_device(sc.channels)],
            helper: true,
            top_up: true,
            hold: None,
            lead_out_frames: lead,
        };
        let case = format!("A1 {} ch, {} kHz, f32, {frames}-frame buffers, {:.0} s", sc.channels, sc.rate / 1000, sc.rt_secs);
        match record(&plan) {
            Ok(r) => {
                let t = &r.timing[0];
                let cut = (lead as f64 * sc.rate as f64 / 48_000.0).round() as u64;
                let frames_got = r.take.as_ref().map_or(0, |d| d.frames());
                let want = r.delivered[0].saturating_sub(cut) as usize;
                let ex = r.take.as_ref().map(|d| check_take(&d.ch, &(0..sc.channels).collect::<Vec<_>>(), cut, want)).unwrap_or_default();
                let ok = ex.exact() && frames_got == want && r.allocs[0] == 0 && t.over == 0 && !r.overrun_reported;
                rows.push(row(
                    "A",
                    case,
                    if ok { Verdict::Ok } else { Verdict::Problem },
                    format!(
                        "{}; {} frames ({} expected after cut_lead took {cut}); {} allocations in callbacks; {}; overrun reported: {}; device thread late {} times",
                        ex.text(),
                        frames_got,
                        want,
                        r.allocs[0],
                        t.text(),
                        r.overrun_reported,
                        r.late_deliveries
                    ),
                ));
            }
            Err(e) => rows.push(row("A", case, Verdict::Problem, e)),
        }
    }
    rows
}

/// An A2 case: its name, the pool helper running, the interface's top-up, a hold of the
/// engine's lock (when, how long) and the seconds recorded.
type StallCase = (&'static str, bool, bool, Option<(f64, Duration)>, f64);

/// A2: the interface stalled (helper only), the helper missing (nothing refills the pool), and
/// the interface holding the engine's lock: lost samples are written as silence in place and
/// reported, never silent.
pub fn part_a_stalls(sc: &Scale) -> Vec<Row> {
    let mut rows = Vec::new();
    let codes: Vec<usize> = (0..sc.channels).collect();
    // the pool lasts this long without a refill (the case below must outlast it)
    let ahead_secs = (crate::engine::RecBuf::ahead_chunks(sc.channels, sc.rate) * crate::engine::REC_CHUNK) as f64 / sc.rate as f64;
    let long = (ahead_secs + 2.0).max(sc.rt_secs);
    // what an input device keeps while the lock is held (its ring, ISSUES #796)
    let ring_secs = crate::engine::InputState::new(sc.channels, sc.rate as f64).room_frames() as f64 / sc.rate as f64;
    let within = Duration::from_secs_f64(ring_secs * 0.6);
    let beyond = Duration::from_secs_f64(ring_secs * 2.0 + 0.1);
    let cases: [StallCase; 4] = [
        ("A2 interface stalled (no top-up), pool helper only", true, false, None, long),
        ("A2 pool helper missing, interface stalled", false, false, None, long),
        ("A2 interface holds the engine's lock within the input's ring", true, true, Some((sc.rt_secs * 0.3, within)), sc.rt_secs),
        ("A2 interface holds the engine's lock past the input's ring", true, true, Some((sc.rt_secs * 0.3, beyond)), sc.rt_secs.max(beyond.as_secs_f64() * 2.0)),
    ];
    for (name, helper, top_up, hold, secs) in cases {
        let plan = RecPlan { rate: sc.rate, frames: 64, secs, devices: vec![main_device(sc.channels)], helper, top_up, hold, lead_out_frames: 0 };
        let case = format!(
            "{name}{}, {} ch, {:.1} s (pool lasts {:.1} s, ring {:.2} s)",
            hold.map(|h| format!(" ({:.0} ms)", h.1.as_secs_f64() * 1e3)).unwrap_or_default(),
            sc.channels,
            secs,
            ahead_secs,
            ring_secs
        );
        let Ok(r) = record(&plan) else {
            rows.push(row("A", case, Verdict::Problem, "the take could not start"));
            continue;
        };
        let got = r.take.as_ref().map_or(0, |d| d.frames());
        let want = r.delivered[0] as usize;
        let ex = r.take.as_ref().map(|d| check_take(&d.ch, &codes, 0, want)).unwrap_or_default();
        // lost samples must be silence in place (the rest exact and aligned), and reported
        let in_place = ex.wrong == ex.silent;
        let expect_loss = !helper || hold.is_some_and(|h| h.1.as_secs_f64() > ring_secs);
        let verdict = match (expect_loss, ex.exact(), r.overrun_reported, in_place && got == want) {
            (false, true, false, true) => Verdict::Ok,
            (true, _, true, true) => Verdict::Ok,
            _ => Verdict::Problem,
        };
        rows.push(row(
            "A",
            case,
            verdict,
            format!(
                "{}; {got} of {want} frames kept; lost samples silent in place: {in_place}; overrun reported: {}",
                ex.text(),
                r.overrun_reported
            ),
        ));
    }
    rows
}

/// How well channels of a device whose clock was followed (resampled to the take's `n` frames,
/// ISSUES #797) line up, the device running `clock` times the main one's rate: (samples checked,
/// samples whose code names the device's own frame `i × clock` within one, the worst miss at the
/// end in frames). Samples next to the code's wrap points (every 65,536) are left out:
/// interpolating across one is no measure.
pub fn check_follow(ch: &[Vec<f32>], codes: &[usize], clock: f64, n: usize, m: usize, tol: i64) -> (usize, usize, f64) {
    let (mut checked, mut ok, mut end) = (0usize, 0usize, 0f64);
    let scale = clock;
    // the last of the device's own frames that falls inside the take
    let last = ((n.saturating_sub(1)) as f64).min((m.saturating_sub(1)) as f64 / scale) as usize;
    for (c, data) in ch.iter().enumerate() {
        let want_c = codes.get(c).copied().unwrap_or(c);
        for (i, v) in data.iter().enumerate().take(last + 1) {
            let own = i as f64 * scale;
            let low = (own as u64) & 0xFFFF;
            if !(4..0xFFFF - 4).contains(&low) {
                continue;
            }
            checked += 1;
            let Some((dc, got)) = decode(*v) else { continue };
            let want = (own.round() as u64) & 0x1FFFF;
            let miss = (got as i64 - want as i64).abs();
            if dc == want_c && miss <= tol {
                ok += 1;
            }
            if i == last {
                end = end.max(miss as f64);
            }
        }
    }
    (checked, ok, end)
}

/// A3: several input devices on clocks of their own: the main device's channels exact; an extra
/// device off the main clock is resampled to it (ISSUES #797), each sample lined up with its own
/// time; one on the same clock is exact, cut or padded a frame or two by `even_out`.
pub fn part_a_devices(sc: &Scale) -> Vec<Row> {
    let half = sc.channels / 2;
    let quarter = (sc.channels - half) / 2;
    let devices = vec![
        SimDevice { first: 0, chans: half, clock: 1.0, main: true },
        SimDevice { first: half, chans: quarter, clock: 1.0 + 100e-6, main: false },
        SimDevice { first: half + quarter, chans: sc.channels - half - quarter, clock: 1.0 - 100e-6, main: false },
    ];
    let plan = RecPlan { rate: sc.rate, frames: 64, secs: sc.rt_secs, devices: devices.clone(), helper: true, top_up: true, hold: None, lead_out_frames: 0 };
    let case = format!("A3 three devices ({half}+{quarter}+{} ch), clocks 0 / +100 / -100 ppm", sc.channels - half - quarter);
    let r = match record(&plan) {
        Ok(r) => r,
        Err(e) => return vec![row("A", case, Verdict::Problem, e)],
    };
    let Some(take) = r.take else { return vec![row("A", case, Verdict::Problem, "no take")] };
    let n = take.frames();
    let mut parts = Vec::new();
    let mut all_exact = true;
    let mut worst_end = 0f64;
    for (k, d) in devices.iter().enumerate() {
        let got = r.delivered[k] as usize;
        let chans = &take.ch[d.first..d.first + d.chans];
        let codes: Vec<usize> = (d.first..d.first + d.chans).collect();
        if !d.main && (d.clock - 1.0).abs() * n as f64 > 8.0 {
            let (checked, ok, end) = check_follow(chans, &codes, d.clock, n, got, 2);
            let lined = checked > 0 && ok as f64 >= checked as f64 * 0.999 && end <= 2.0;
            all_exact &= lined;
            worst_end = worst_end.max(end);
            parts.push(format!("device {k}: its {got} frames resampled to the main clock's {n}: {ok} of {checked} samples within a sample of their own time, the last {end:.0} frames off"));
            continue;
        }
        let ex = check_take(chans, &codes, 0, got.min(n));
        all_exact &= ex.exact();
        let tail_silent = got < n && chans.iter().all(|c| c[got..].iter().all(|v| *v == 0.0));
        parts.push(format!(
            "device {k}: {} of its {got} frames exact{}{}",
            if ex.exact() { "all" } else { "NOT all" },
            if ex.exact() { String::new() } else { format!(" ({})", ex.text()) },
            if got < n { format!(", {} frames of silence padded at the end{}", n - got, if tail_silent { "" } else { " (not silent!)" }) } else if got > n { format!(", {} frames cut", got - n) } else { String::new() }
        ));
    }
    vec![
        row(
            "A",
            case.clone(),
            if all_exact { Verdict::Ok } else { Verdict::Problem },
            format!("take {n} frames (main device's); {}; overrun reported: {}; device callbacks: {}", parts.join("; "), r.overrun_reported, r.timing.iter().map(|t| format!("max {:.0} µs of {:.0}", t.max_us, t.deadline_us)).collect::<Vec<_>>().join(", ")),
        ),
        row(
            "A",
            "A3 clock drift between devices",
            if worst_end <= 2.0 { Verdict::Ok } else { Verdict::Problem },
            format!(
                "the extra devices ran {} and {} frames off the main device's in {:.0} s (±100 ppm); followed to the main clock, the last samples are at most {worst_end:.0} frame off (it was {} frames, 360 ms an hour)",
                r.delivered.get(1).copied().unwrap_or(0) as i64 - r.delivered[0] as i64,
                r.delivered.get(2).copied().unwrap_or(0) as i64 - r.delivered[0] as i64,
                sc.rt_secs,
                r.delivered.get(1).copied().unwrap_or(0).abs_diff(r.delivered[0])
            ),
        ),
    ]
}

/// A4: a long take: memory per minute, the copy at Stop, and how long this computer can record.
/// Fed as fast as the code takes it (not in real time), through the same callback code, with
/// the interface's top-up as it runs; never more than half the free memory at the peak.
pub fn part_a_long(sc: &Scale) -> Vec<Row> {
    let mut rows = Vec::new();
    let free = crate::sysinfo::available_memory().unwrap_or(8 << 30) as f64;
    let per_min = sc.channels as f64 * sc.rate as f64 * 60.0 * 4.0;
    // the peak is about twice the take (its chunks and the copy Stop makes), and never more
    // than half the free memory
    let minutes = (free * 0.5 / (2.0 * per_min) * 0.9).min(sc.long_max_min).max(0.01);
    let mut eng = crate::engine::Engine::new();
    eng.simulate_input(sc.channels, &[], sc.rate);
    if let Err(e) = eng.begin_take(true) {
        return vec![row("A", "A4 long take", Verdict::Problem, e)];
    }
    let (shared, wake) = eng.shared_state();
    let frames = 4096usize;
    let total = (minutes * 60.0 * sc.rate as f64) as u64;
    let mut buf = vec![0.0f32; frames * sc.channels];
    let mut owed = crate::engine::InputState::new(sc.channels, sc.rate as f64);
    let mem0 = crate::sysinfo::process_memory().unwrap_or(0) as f64;
    let mut marks: Vec<(f64, f64)> = Vec::new();
    let started = Instant::now();
    let mut n = 0u64;
    let mut next_mark = sc.rate as u64 * 30;
    while n < total {
        for f in 0..frames {
            for c in 0..sc.channels {
                buf[f * sc.channels + c] = code(c, n + f as u64);
            }
        }
        crate::engine::main_input_block(&shared, &buf, sc.channels, sc.rate as f64, &mut owed, 0, &wake);
        n += frames as u64;
        if (n / frames as u64).is_multiple_of(16) {
            eng.top_up_recording();
        }
        if n >= next_mark {
            marks.push((n as f64 / sc.rate as f64, crate::sysinfo::process_memory().unwrap_or(0) as f64 - mem0));
            next_mark += sc.rate as u64 * 30;
        }
    }
    let fed = started.elapsed().as_secs_f64();
    let mem_take = crate::sysinfo::process_memory().unwrap_or(0) as f64 - mem0;
    // the copy at Stop, its peak watched from another thread
    let peak = Arc::new(Mutex::new(0f64));
    let watching = Arc::new(AtomicBool::new(true));
    let watcher = {
        let (peak, watching) = (peak.clone(), watching.clone());
        std::thread::spawn(move || {
            while watching.load(Ordering::Relaxed) {
                let m = crate::sysinfo::process_memory().unwrap_or(0) as f64;
                if let Ok(mut p) = peak.lock() {
                    *p = p.max(m);
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        })
    };
    let stop_t = Instant::now();
    let take = eng.stop_recording();
    let stop_secs = stop_t.elapsed().as_secs_f64();
    watching.store(false, Ordering::Relaxed);
    let _ = watcher.join();
    let peak = peak.lock().map(|p| *p).unwrap_or(0.0) - mem0;
    let overrun = eng.lock().rec_overrun;
    let codes: Vec<usize> = (0..sc.channels).collect();
    let ex = take.as_ref().map(|d| check_take(&d.ch, &codes, 0, n as usize)).unwrap_or_default();
    let measured_per_min = marks.last().map_or(per_min, |(s, m)| m / s * 60.0);
    rows.push(row(
        "A",
        format!("A4 long take, {} ch at {} kHz, {:.1} min", sc.channels, sc.rate / 1000, minutes),
        if ex.exact() && !overrun { Verdict::Ok } else { Verdict::Problem },
        format!(
            "{}; memory {} a minute (the audio itself {}), {} at Stop; fed in {:.1} s",
            ex.text(),
            gb(measured_per_min),
            gb(per_min),
            gb(mem_take),
            fed
        ),
    ));
    let ratio = if mem_take > 0.0 { peak / mem_take } else { 0.0 };
    rows.push(row(
        "A",
        "A4 the copy at Stop",
        if ratio > 1.6 { Verdict::Problem } else { Verdict::Info },
        format!(
            "Stop took {:.2} s; the memory peaked at {} for a take of {} ({ratio:.2}x): `RecBuf::take` joins one channel at a time and frees its chunks as it goes",
            stop_secs,
            gb(peak),
            gb(mem_take)
        ),
    ));
    let free_now = crate::sysinfo::available_memory().unwrap_or(free as u64) as f64 + mem_take;
    let rec_min = free_now / (measured_per_min * ratio.max(1.0));
    rows.push(row(
        "A",
        "A4 how long this computer can record",
        Verdict::Info,
        format!(
            "with {} free, about {:.0} min of {} channels at {} kHz (Stop included). While recording the status bar shows the minutes the free memory still holds, the person is told at {} minutes left, and below {} seconds (or when the take's chunks can't be had) the take stops and is kept; the join at Stop asks for each channel's memory with a check, and a take it can't join is written to the recordings folder from its chunks (ISSUES #798)",
            gb(free_now),
            rec_min,
            sc.channels,
            sc.rate / 1000,
            crate::app::REC_WARN_MINUTES,
            crate::app::REC_STOP_MINUTES * 60.0
        ),
    ));
    drop(take);
    rows
}

/// A5: saving a take at the highest quality and reading it back: WAV 32-bit float (RF64 past
/// 4 GB), the integer WAVs, AIFF, FLAC 24-bit, and the lossy formats (refused for so many
/// channels).
pub fn part_a_save(sc: &Scale, dir: &Path) -> Vec<Row> {
    let mut rows = Vec::new();
    let _ = std::fs::create_dir_all(dir);
    let make = |secs: f64| -> AudioData {
        let n = (secs * sc.rate as f64) as u64;
        AudioData { rate: sc.rate, ch: (0..sc.channels).map(|c| (0..n).map(|i| code(c, i)).collect()).collect() }
    };
    let codes: Vec<usize> = (0..sc.channels).collect();
    let dither = crate::prefs::dither_lsb();
    let one = |name: &str, d: &AudioData, bits: u16, float: bool, exact_bits: u32| -> Row {
        let p = dir.join(name);
        let t = Instant::now();
        let saved = crate::audio::save_any(&p, d, bits, float, false);
        let save_s = t.elapsed().as_secs_f64();
        let size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        let case = format!("A5 save {name} ({} ch, {} kHz, {:.0} s)", d.channels(), d.rate / 1000, d.duration());
        let result = match saved {
            Err(e) => {
                // a refusal with a message is a correct answer for formats that can't hold it
                row("A", case, Verdict::Info, format!("refused: {e}"))
            }
            Ok(()) => {
                let t = Instant::now();
                let back = crate::audio::load(&p);
                let load_s = t.elapsed().as_secs_f64();
                let res = match back {
                    Err(e) => (Verdict::Problem, format!("saved ({}) but not read back: {e}", gb(size as f64))),
                    Ok(l) => {
                        let rf64 = std::fs::File::open(&p).ok().and_then(|mut f| {
                            let mut h = [0u8; 4];
                            std::io::Read::read_exact(&mut f, &mut h).ok().map(|_| h == *b"RF64")
                        });
                        let (ok, what) = if exact_bits == 0 {
                            // lossy: the channels and the length, not the samples
                            (l.data.channels() == d.channels(), format!("lossy, {} channels read back", l.data.channels()))
                        } else if exact_bits == 32 || (exact_bits == 24 && dither == 0.0) {
                            let ex = check_take(&l.data.ch, &codes, 0, d.frames());
                            (ex.exact() && l.data.channels() == d.channels(), ex.text())
                        } else {
                            // an integer file with dither on (Preferences > Data) carries its noise:
                            // within the dither and a step
                            let q = (1.0 + dither) / (1u32 << (exact_bits - 1)) as f32;
                            let worst = d.ch.iter().zip(&l.data.ch).flat_map(|(a, b)| a.iter().zip(b).map(|(x, y)| (x - y).abs())).fold(0.0f32, f32::max);
                            (
                                worst <= q && l.data.channels() == d.channels(),
                                format!("within {worst:.2e} (a {exact_bits}-bit step{} is {q:.2e})", if dither > 0.0 { format!(" with {dither} LSB of dither") } else { String::new() }),
                            )
                        };
                        (
                            if ok { Verdict::Ok } else { Verdict::Problem },
                            format!(
                                "{what}; {} written in {save_s:.1} s ({:.0} MB/s), read in {load_s:.1} s{}",
                                gb(size as f64),
                                size as f64 / 1e6 / save_s.max(1e-9),
                                if rf64 == Some(true) { "; RF64" } else { "" }
                            ),
                        )
                    }
                };
                row("A", case, res.0, res.1)
            }
        };
        let _ = std::fs::remove_file(&p);
        result
    };
    if sc.rf64 {
        // past 4 GB: about 90 s of 64 channels at 192 kHz
        let secs = (4.2 * 1_073_741_824.0 / (sc.channels as f64 * sc.rate as f64 * 4.0)).ceil();
        let free = crate::sysinfo::available_memory().unwrap_or(0) as f64;
        let need = secs * sc.channels as f64 * sc.rate as f64 * 4.0 * 3.0;
        if need < free * 0.5 {
            let d = make(secs);
            rows.push(one("take-rf64.wav", &d, 32, true, 32));
        } else {
            rows.push(row("A", "A5 WAV past 4 GB", Verdict::Info, format!("skipped: needs {} of {} free", gb(need), gb(free))));
        }
    }
    let d = make(sc.save_secs);
    rows.push(one("take-float.wav", &d, 32, true, 32));
    rows.push(one("take-int32.wav", &d, 32, false, 32));
    rows.push(one("take-int24.wav", &d, 24, false, 24));
    rows.push(one("take-int16.wav", &d, 16, false, 16));
    rows.push(one("take.aif", &d, 24, false, 24));
    rows.push(one("take.flac", &d, 24, false, 24));
    rows.push(one("take.mp3", &d, 16, false, 0));
    rows.push(one("take.m4a", &d, 16, false, 0));
    rows
}

// ------------------------------------------------------------------------------------------
// Part B: effects and automation.

/// The built-in effects (no plug-ins).
fn builtin_effects() -> Vec<Effect> {
    Effect::all_defaults().into_iter().filter(|e| !matches!(e, Effect::Plugin { .. } | Effect::Imported { .. })).collect()
}

/// A little noise and a tone, as an effect's input.
fn test_input(rate: u32, frames: usize, seed: &mut u32) -> Vec<Vec<f32>> {
    (0..2)
        .map(|c| {
            (0..frames)
                .map(|i| {
                    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let noise = (*seed >> 9) as f32 / (1u32 << 23) as f32 - 0.5;
                    0.3 * (i as f32 * 2.0 * std::f32::consts::PI * (220.0 + 110.0 * c as f32) / rate as f32).sin() + 0.05 * noise
                })
                .collect()
        })
        .collect()
}

/// B1: each built-in effect's cost at the full rate (stereo, 512-frame blocks), as a share of
/// the block's own time: what one instance takes of one core.
pub fn part_b_cost(sc: &Scale) -> Vec<Row> {
    crate::engine::flush_denormals_to_zero();
    let frames = 512usize;
    let block = frames as f64 / sc.rate as f64;
    let blocks = ((0.25 / block) as usize).max(4);
    let mut seed = 1u32;
    let input = test_input(sc.rate, frames, &mut seed);
    let mut costs: Vec<(String, f64)> = Vec::new();
    let mut broken = Vec::new();
    for e in builtin_effects() {
        let mut p = e.make(sc.rate as f32);
        p.prepare(2);
        let mut buf = input.clone();
        for _ in 0..4 {
            buf.clone_from(&input);
            p.process(&mut buf);
        }
        let t = Instant::now();
        for _ in 0..blocks {
            buf.clone_from(&input);
            p.process(&mut buf);
            if buf.iter().flatten().any(|v| !v.is_finite()) && !broken.contains(&e.name().to_string()) {
                broken.push(e.name().to_string());
            }
        }
        costs.push((e.name().to_string(), t.elapsed().as_secs_f64() / blocks as f64 / block * 100.0));
    }
    costs.sort_by(|a, b| b.1.total_cmp(&a.1));
    let total: f64 = costs.iter().map(|c| c.1).sum();
    let mut rows = vec![row(
        "B",
        format!("B1 cost of each of the {} built-in effects (stereo, {} kHz)", costs.len(), sc.rate / 1000),
        if broken.is_empty() { Verdict::Info } else { Verdict::Problem },
        format!(
            "all together {total:.1}% of one core; the dearest: {}{}",
            costs.iter().take(8).map(|(n, c)| format!("{n} {c:.2}%")).collect::<Vec<_>>().join(", "),
            if broken.is_empty() { String::new() } else { format!("; NaN or infinite output: {}", broken.join(", ")) }
        ),
    )];
    if let Some((n, c)) = costs.first().filter(|c| c.1 > 100.0) {
        rows.push(row("B", format!("B1 {n} alone"), Verdict::Problem, format!("{c:.0}% of one core: one instance can't play in real time at {} kHz", sc.rate / 1000)));
    }
    rows
}

/// A session of `tracks` tracks at the full rate, each with a clip, a rack of `chain` built-in
/// effects (going round the list) and lanes on the first two effects' first settings.
fn stress_session(sc: &Scale, secs: f64, lanes: bool) -> (crate::session::Session, Vec<Arc<AudioData>>) {
    let effects = builtin_effects();
    let mut s = crate::session::Session::new("stress", sc.rate, sc.tracks);
    let mut files = Vec::new();
    for (t, tr) in s.tracks.iter_mut().enumerate() {
        let id = t as u64 + 1;
        files.push(Arc::new(crate::dsp::gen_tone(sc.rate, 2, secs as f32, 110.0 + 7.0 * t as f32, crate::dsp::Wave::Sawtooth, -18.0)));
        tr.clips.push(crate::session::Clip { auto_in: false, auto_out: false, ..crate::session::Clip::new(1000 + id, id, format!("t{t}"), 0.0, secs) });
        tr.rack = (0..sc.chain).map(|k| EffectSlot::new(effects[(t * sc.chain + k) % effects.len()].clone())).collect();
        if lanes {
            for slot in 0..sc.chain.min(2) {
                let e = &tr.rack[slot].effect;
                if let Some((path, label, _, lo, hi)) = e.auto_params().into_iter().next() {
                    let name = e.name().to_string();
                    let i = tr.auto.param_mut(&format!("fx.{slot}.{path}"), &label, &name, lo, hi);
                    tr.auto.params[i].env = vec![(0.0, lo), (secs * 0.5, hi), (secs, lo)];
                }
            }
        }
    }
    (s, files)
}

/// On this (an audio) thread: denormals flushed, the effect builder running, and `mix`'s live
/// chains made at `rate`, as playback sets them up.
fn live_cache(mix: &crate::session::Mix, rate: f32) -> crate::session::ChainCache {
    crate::engine::flush_denormals_to_zero();
    crate::dsp::start_effect_builder();
    crate::session::ChainCache::live_synced(mix, rate)
}

/// B2: the session played through the live path (`render_mix` with the live chain cache and the
/// effect builder), block by block, timed against each block's deadline, with lanes moving.
pub fn part_b_session(sc: &Scale) -> Vec<Row> {
    let secs = sc.session_secs;
    let (s, files) = stress_session(sc, secs + 0.5, true);
    let mix = s.snapshot(&|id| files.get(id as usize - 1).cloned());
    let rate = sc.rate as f32;
    let frames = 512usize;
    let blocks = (secs * sc.rate as f64 / frames as f64) as usize;
    let block = Duration::from_secs_f64(frames as f64 / sc.rate as f64);
    let handle = std::thread::Builder::new().name("stress-audio".into()).spawn(move || {
        let mut cache = live_cache(&mix, rate);
        let (mut out, mut tmp, mut peaks) = (Vec::new(), Vec::new(), Vec::new());
        let mut ns = Vec::with_capacity(blocks);
        let (mut allocs, mut bad) = (0usize, 0usize);
        // the first blocks make buffers and take the builder's first answers: counted from
        // the next on; the pool's workers render tracks for this thread, and their allocations
        // count too, from the same block (ISSUES #806)
        const WARM_BLOCKS: usize = 9;
        let mut workers_from = 0;
        // blocks are asked for at the device's pace (block `k` at `k` block times from the
        // start, at once when behind), as a sound card asks: back to back, a late block's
        // workers would still be busy for the next several, which a device leaves time for
        let run_start = Instant::now();
        for k in 0..blocks {
            if k == WARM_BLOCKS {
                workers_from = crate::alloc_count::audio_workers();
            }
            let due = run_start + block * k as u32;
            while Instant::now() < due {
                std::hint::spin_loop();
            }
            let t0 = k as f64 * frames as f64 / rate as f64;
            let started = Instant::now();
            // as a sound card's callback: the block's clock starts here, and the pool has the
            // time of a device that queues two blocks (ISSUES #839)
            cache.block_start = Some(started);
            cache.block_time = crate::session::pool_budget(frames, f64::from(rate), Some(block * 2));
            let ((), a) = crate::alloc_count::count(|| crate::session::render_mix(&mix, &mut cache, rate, t0, frames, &mut out, &mut tmp, &mut peaks));
            ns.push(started.elapsed().as_nanos().min(u32::MAX as u128) as u32);
            if k >= WARM_BLOCKS {
                allocs += a;
            }
            bad += out.iter().flatten().filter(|v| !v.is_finite()).count();
        }
        // over the same blocks as this thread's (none in a run that short)
        if blocks > WARM_BLOCKS {
            allocs += crate::alloc_count::audio_workers().saturating_sub(workers_from);
        }
        // blocks the track workers made late: each came back silent, at once (ISSUES #821), so
        // it costs this thread nothing and would flatter the timing if it were not told
        let late = cache.take_late();
        (ns, allocs, bad, late)
    });
    let Ok(Ok((mut ns, allocs, bad, late))) = handle.map(|h| h.join()) else {
        return vec![row("B", "B2 session", Verdict::Problem, "the render thread failed")];
    };
    let t = timing(&mut ns, block);
    let fits = sc.tracks as f64 * t.deadline_us / t.mean_us.max(1e-9);
    vec![row(
        "B",
        format!("B2 {} tracks × {} effects at {} kHz, lanes moving, {frames}-frame blocks", sc.tracks, sc.chain, sc.rate / 1000),
        if t.mean_us > t.deadline_us || bad > 0 || allocs > 0 { Verdict::Problem } else { Verdict::Ok },
        format!(
            "{}; {late} blocks silent (the track workers late: a dropout); real-time headroom {:.2}x (about {:.0} such tracks would fit); {allocs} allocations on the audio thread and its track workers; {bad} NaN/inf samples out",
            t.text(),
            t.deadline_us / t.mean_us.max(1e-9),
            fits
        ),
    )]
}

/// How a setting moves in the automation sweep.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Move {
    Still,
    /// Held at one value from the start.
    Hold(f32),
    /// Every block, smoothly from its lowest to its highest and back.
    Smooth,
    /// Lowest and highest, every 100 ms.
    Jumps,
    /// One small step, in the effect's tail.
    Nudge,
}

/// What one automated render showed.
#[derive(Default, Debug)]
struct AutoRender {
    out: Vec<Vec<f32>>,
    nonfinite: usize,
    subnormal: usize,
    /// Changes that could not be made in place, and those whose processor was replaced
    /// (its state, a tail or a delay line, gone).
    rebuilds: usize,
    replaced: usize,
    /// Nanoseconds per block while the tone sounds and in the silence after it.
    busy_ns: f64,
    tail_ns: f64,
}

/// Render `e` (stereo, 64-frame blocks at `rate`) over a tone then silence, with `path` moving as
/// `mv`, applying each change as the live chain does: in place (`set_auto`, `update`), else a new
/// processor that the playing one takes the settings of (`retune`) or that replaces it.
fn auto_render(e: &Effect, path: &str, lo: f32, hi: f32, mv: Move, rate: u32, secs: f64) -> AutoRender {
    let frames = 64usize;
    let blocks = (secs * rate as f64 / frames as f64) as usize;
    let tone_blocks = blocks * 2 / 5;
    let nudge_at = blocks / 2;
    let mut cur = e.clone();
    let mut p = cur.make(rate as f32);
    p.prepare(2);
    let mut r = AutoRender { out: (0..2).map(|_| Vec::with_capacity(blocks * frames)).collect(), ..Default::default() };
    let (mut busy, mut tail) = (0u128, 0u128);
    let start_v = cur.auto_params().into_iter().find(|x| x.0 == path).map_or(lo, |x| x.2);
    let mut last = start_v;
    for k in 0..blocks {
        let v = match mv {
            Move::Still => start_v,
            Move::Hold(h) => h,
            Move::Smooth => {
                let ph = (k as f32 * frames as f32 / rate as f32 / 0.5).fract();
                lo + (hi - lo) * (1.0 - (2.0 * ph - 1.0).abs())
            }
            Move::Jumps => {
                if (((k * frames) as f64 / rate as f64 / 0.1) as usize).is_multiple_of(2) { lo } else { hi }
            }
            Move::Nudge => {
                if k >= nudge_at { start_v + (hi - lo) * 0.05 * if start_v + (hi - lo) * 0.05 <= hi { 1.0 } else { -1.0 } } else { start_v }
            }
        };
        if v != last && cur.set_auto_param(path, v) {
            last = v;
            if !(p.set_auto(&cur, path, v) || p.update(&cur)) {
                r.rebuilds += 1;
                let mut fresh = cur.make(rate as f32);
                fresh.prepare(2);
                if !p.retune(fresh.as_ref()) {
                    r.replaced += 1;
                    p = fresh;
                }
            }
        }
        let mut buf: Vec<Vec<f32>> = (0..2)
            .map(|c| {
                (0..frames)
                    .map(|i| {
                        if k < tone_blocks {
                            0.4 * ((k * frames + i) as f32 * 2.0 * std::f32::consts::PI * (300.0 + 50.0 * c as f32) / rate as f32).sin()
                        } else {
                            0.0
                        }
                    })
                    .collect()
            })
            .collect();
        let t = Instant::now();
        p.process(&mut buf);
        let dt = t.elapsed().as_nanos();
        if k < tone_blocks {
            busy += dt;
        } else if k > tone_blocks + 4 {
            tail += dt;
        }
        for (o, b) in r.out.iter_mut().zip(buf) {
            r.nonfinite += b.iter().filter(|v| !v.is_finite()).count();
            r.subnormal += b.iter().filter(|v| v.is_subnormal()).count();
            o.extend(b);
        }
    }
    r.busy_ns = busy as f64 / tone_blocks.max(1) as f64;
    r.tail_ns = tail as f64 / (blocks - tone_blocks - 5).max(1) as f64;
    r
}

/// The largest jump between neighbouring samples, ignoring non-finite ones.
fn max_step(out: &[Vec<f32>]) -> f32 {
    out.iter().flat_map(|c| c.windows(2).map(|w| (w[1] - w[0]).abs())).filter(|d| d.is_finite()).fold(0.0, f32::max)
}

/// The largest jump between neighbouring samples as a share of the output's own peak: a louder
/// output (a gain turned up) moves further per sample without clicking, so it is measured
/// against itself.
fn rel_step(out: &[Vec<f32>]) -> (f32, f32) {
    let peak = out.iter().flatten().filter(|v| v.is_finite()).fold(0.0f32, |m, v| m.max(v.abs()));
    let step = max_step(out);
    (step, if peak > 1e-6 { step / peak } else { 0.0 })
}

fn rms(c: &[f32]) -> f32 {
    (c.iter().map(|v| v * v).sum::<f32>() / c.len().max(1) as f32).sqrt()
}

/// B3: every automatable setting of every built-in effect, moved every block and in jumps: no
/// non-finite or subnormal samples, no slowdown in the silence (denormals), no clicks from smooth
/// moves, and a small change in the effect's tail never cuts it (the processor keeps its state:
/// a tail or delay line rings on as it does unchanged; #528).
pub fn part_b_automation(sc: &Scale) -> Vec<Row> {
    crate::engine::flush_denormals_to_zero();
    let rate = 48_000u32;
    let secs = if sc.rate >= 96_000 { 1.0 } else { 0.3 };
    let effects = builtin_effects();
    let limit = if sc.channels >= 64 { usize::MAX } else { 3 };
    let (mut params, mut broken, mut clicks, mut resets, mut rebuilt_no_state, mut slow) = (0usize, vec![], vec![], vec![], vec![], vec![]);
    for e in effects.iter().take(limit) {
        let still_any = auto_render(e, "", 0.0, 0.0, Move::Still, rate, secs);
        let (_, base_rel) = rel_step(&still_any.out);
        let list = e.auto_params();
        for (path, label, _v, lo, hi) in list.iter().take(if limit == usize::MAX { usize::MAX } else { 2 }) {
            params += 1;
            let name = format!("{}: {label}", e.name());
            let smooth = auto_render(e, path, *lo, *hi, Move::Smooth, rate, secs);
            let jumps = auto_render(e, path, *lo, *hi, Move::Jumps, rate, secs);
            for (what, r) in [("moved each block", &smooth), ("jumping", &jumps)] {
                if r.nonfinite > 0 || r.subnormal > 0 {
                    broken.push(format!("{name} ({what}): {} non-finite, {} subnormal", r.nonfinite, r.subnormal));
                }
                if r.tail_ns > 4.0 * r.busy_ns.max(2_000.0) {
                    slow.push(format!("{name} ({what}): silence {:.0}x slower", r.tail_ns / r.busy_ns.max(1.0)));
                }
            }
            // against the same effect held still at its lowest and highest values too: a boost
            // of the highs or a pushed clipper steepens the sound at any fixed setting, which is
            // no click; a click is a step the moving setting makes and no fixed one does
            let held = [*lo, *hi].iter().map(|v| rel_step(&auto_render(e, path, *lo, *hi, Move::Hold(*v), rate, secs).out).1).fold(base_rel, f32::max);
            let (step, rel) = rel_step(&smooth.out);
            if step > 0.05 && rel > 3.0 * held.max(0.01) {
                clicks.push(format!("{name}: a jump of {:.0}% of the peak (held still at most {:.0}%)", rel * 100.0, held * 100.0));
            }
            // a small change in the tail: the tail rings on as it does unchanged
            let nudged = auto_render(e, path, *lo, *hi, Move::Nudge, rate, secs);
            let blocks = (secs * rate as f64 / 64.0) as usize;
            let at = blocks / 2 * 64;
            let win = (rate as usize / 50).min(still_any.out[0].len().saturating_sub(at));
            let before = rms(&still_any.out[0][at..at + win]).max(rms(&still_any.out[1][at..at + win]));
            let after = rms(&nudged.out[0][at..at + win]).max(rms(&nudged.out[1][at..at + win]));
            if nudged.replaced > 0 {
                if before > 1e-4 && after < before * 0.2 {
                    resets.push(format!("{name}: tail {before:.4} -> {after:.4}"));
                } else if before > 1e-4 {
                    rebuilt_no_state.push(format!("{name} (replaced, tail {before:.4} -> {after:.4})"));
                } else {
                    rebuilt_no_state.push(name.clone());
                }
            } else if before > 1e-4 && after < before * 0.05 {
                resets.push(format!("{name}: tail {before:.4} -> {after:.4} without a new processor"));
            }
        }
    }
    let list = |v: &[String]| if v.is_empty() { "none".to_string() } else { v.iter().take(60).cloned().collect::<Vec<_>>().join("; ") + if v.len() > 60 { " …" } else { "" } };
    vec![
        row("B", format!("B3 {params} settings of {} effects automated each block and in jumps: NaN, inf, subnormal", effects.len().min(limit)), if broken.is_empty() { Verdict::Ok } else { Verdict::Problem }, list(&broken)),
        row("B", "B3 denormal slowdown in the silence after the sound", if slow.is_empty() { Verdict::Ok } else { Verdict::Problem }, list(&slow)),
        row("B", "B3 clicks from settings moved each block", if clicks.is_empty() { Verdict::Ok } else { Verdict::Problem }, format!("{} settings: {}", clicks.len(), list(&clicks))),
        row("B", "B3 a change in the tail resets the effect (tail cut, as #528 was)", if resets.is_empty() { Verdict::Ok } else { Verdict::Problem }, format!("{} settings: {}", resets.len(), list(&resets))),
        row("B", "B3 changes that build a new processor (no audible state lost)", Verdict::Info, format!("{} settings: {}", rebuilt_no_state.len(), list(&rebuilt_no_state))),
    ]
}

/// B4: an automation change that can't be applied: a lane naming a setting the effect no longer
/// has, a lane whose slot now holds another effect. The live path skips them; the lane list
/// marks them and playback names them (ISSUES #802).
pub fn part_b_errors() -> Vec<Row> {
    let rate = 48_000u32;
    let secs = 0.5f64;
    let mut s = crate::session::Session::new("lanes", rate, 1);
    let data = Arc::new(crate::dsp::gen_tone(rate, 2, secs as f32, 440.0, crate::dsp::Wave::Sine, -6.0));
    let tr = &mut s.tracks[0];
    tr.clips.push(crate::session::Clip { auto_in: false, auto_out: false, ..crate::session::Clip::new(9, 1, "t".into(), 0.0, secs) });
    tr.rack = vec![EffectSlot::new(Effect::Amplify { gain_db: 0.0 })];
    // a lane on a setting Amplify doesn't have (the effect was changed after it was drawn)
    let i = tr.auto.param_mut("fx.0.no_such_setting", "Gone", "Amplify", -40.0, 24.0);
    tr.auto.params[i].env = vec![(0.0, -40.0)];
    let mix = s.snapshot(&|_| Some(data.clone()));
    let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
    let (mut out, mut tmp, mut peaks) = (Vec::new(), Vec::new(), Vec::new());
    crate::session::render_mix(&mix, &mut cache, rate as f32, 0.1, 4800, &mut out, &mut tmp, &mut peaks);
    let level = out.first().map_or(0.0, |c| rms(c));
    let tr = &s.tracks[0];
    let why = tr.auto.params.first().and_then(|p| crate::lanes::lane_problem(tr, p));
    let said = crate::lanes::session_lane_problems(&s);
    vec![row(
        "B",
        "B4 a lane naming a setting its effect no longer has",
        if why.is_some() && !said.is_empty() { Verdict::Ok } else { Verdict::Problem },
        format!(
            "the output stays at {level:.3} RMS, unautomated; the lane list marks it: {}; playback names it: {}; a rebuild the builder refuses for a second is said in the status line",
            why.unwrap_or("NOT MARKED"),
            said.first().map_or("NOTHING SAID", |s| s.as_str())
        ),
    )]
}

/// B5: the rebuild path under load: list effects (Graphic EQ) on every track with a lane moving
/// each block, the live path asking the effect builder for new processors, while another
/// thread takes builder answers as a scrub's temporary cache does (#781): lanes that stop
/// following are counted.
pub fn part_b_rebuilds(sc: &Scale) -> Vec<Row> {
    let rate = sc.rate as f32;
    let secs = (sc.rt_secs * 0.5).max(0.3);
    let geq = Effect::all_defaults().into_iter().find(|e| matches!(e, Effect::GraphicEq { .. }));
    let Some(geq) = geq else { return vec![row("B", "B5 rebuilds", Verdict::Info, "no Graphic EQ")] };
    let path = geq.auto_params().into_iter().map(|p| p.0).find(|p| p.starts_with("gains")).unwrap_or_default();
    let (mut s, files) = stress_session(&Scale { chain: 1, ..*sc }, secs + 0.5, false);
    for tr in s.tracks.iter_mut() {
        tr.rack = vec![EffectSlot::new(geq.clone())];
        let i = tr.auto.param_mut(&format!("fx.0.{path}"), "Band", "Graphic EQ", -12.0, 12.0);
        tr.auto.params[i].env = vec![(0.0, -12.0), (secs, 12.0)];
    }
    let mix = s.snapshot(&|id| files.get(id as usize - 1).cloned());
    let frames = 256usize;
    let blocks = (secs * sc.rate as f64 / frames as f64) as usize;
    let thief_on = Arc::new(AtomicBool::new(true));
    let stolen = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let thief = {
        let (on, stolen) = (thief_on.clone(), stolen.clone());
        std::thread::spawn(move || {
            while on.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(250));
                crate::dsp::take_built(|_, e, p| {
                    stolen.fetch_add(1, Ordering::Relaxed);
                    crate::dsp::drop_answer_later(e, p);
                });
            }
        })
    };
    let tracks = sc.tracks;
    let handle = std::thread::spawn(move || {
        let mut cache = live_cache(&mix, rate);
        let (mut out, mut tmp, mut peaks) = (Vec::new(), Vec::new(), Vec::new());
        let period = Duration::from_secs_f64(frames as f64 / rate as f64);
        let t0 = Instant::now();
        for k in 0..blocks {
            let due = t0 + period.mul_f64(k as f64);
            while Instant::now() < due {
                std::thread::sleep(Duration::from_micros(200));
            }
            crate::session::render_mix(&mix, &mut cache, rate, k as f64 * frames as f64 / rate as f64, frames, &mut out, &mut tmp, &mut peaks);
        }
        // a second after the last move, each chain should play what its lane asked
        let settle = Instant::now();
        while settle.elapsed() < Duration::from_secs(1) {
            std::thread::sleep(Duration::from_millis(5));
            crate::session::render_mix(&mix, &mut cache, rate, secs, frames, &mut out, &mut tmp, &mut peaks);
        }
        let mut frozen = 0usize;
        for (wanted, chain) in cache.chains.iter().take(tracks) {
            let want = wanted.first().map(|s| serde_json::to_string(&s.effect).unwrap_or_default());
            let playing = chain.playing_effects().next().map(|e| serde_json::to_string(e).unwrap_or_default());
            if want != playing {
                frozen += 1;
            }
        }
        frozen
    });
    let frozen = handle.join().unwrap_or(usize::MAX);
    thief_on.store(false, Ordering::Relaxed);
    let _ = thief.join();
    vec![row(
        "B",
        format!("B5 {} Graphic EQs rebuilt each block, answers taken by a scrub ({} taken)", sc.tracks, stolen.load(Ordering::Relaxed)),
        if frozen == 0 { Verdict::Ok } else { Verdict::Problem },
        format!("{frozen} of {} tracks' EQ still not playing what its lane asked a second after the last move", sc.tracks),
    )]
}

// ------------------------------------------------------------------------------------------
// Part C: the interface under load.

/// A control on screen, as a screen reader is told of it.
#[derive(Clone, Debug)]
pub struct Control {
    pub id: egui::accesskit::NodeId,
    pub role: egui::accesskit::Role,
    pub rect: egui::Rect,
    pub name: String,
    pub enabled: bool,
}

impl Control {
    /// Is it one of the kinds that set a value?
    fn sets_a_value(&self) -> bool {
        use egui::accesskit::Role;
        matches!(self.role, Role::Slider | Role::SpinButton | Role::CheckBox | Role::Switch)
    }
}

/// The app drawn without a screen, as the window draws it (eframe's own test constructors):
/// frames are timed, events given in.
pub struct Window {
    pub ctx: egui::Context,
    pub app: crate::app::App,
    frame: eframe::Frame,
    size: egui::Vec2,
}

impl Window {
    /// The app with the demonstration files (a screenshot path keeps it from opening a sound
    /// card or taking the person's files), its output a simulated device at `rate`.
    pub fn new(rate: u32) -> Window {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let shot = std::env::temp_dir().join(format!("audiocraft-stress-shot-{}.png", std::process::id()));
        let mut app = crate::app::App::new(&cc, Some(shot), true, false, vec![]);
        app.engine.simulate_output(rate);
        let mut w = Window { ctx, app, frame: eframe::Frame::_new_kittest(), size: egui::vec2(1600.0, 1000.0) };
        w.frames(2);
        w
    }

    /// One frame with `events`; how long it took.
    pub fn frame_with(&mut self, events: Vec<egui::Event>) -> Duration {
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            events,
            ..Default::default()
        };
        let t = Instant::now();
        self.pass(raw);
        t.elapsed()
    }

    /// One frame of `raw` as eframe runs it (the raw-input hook first); its output, the GPU
    /// uploads dropped.
    fn pass(&mut self, mut raw: egui::RawInput) -> egui::FullOutput {
        eframe::App::raw_input_hook(&mut self.app, &self.ctx, &mut raw);
        let (app, frame) = (&mut self.app, &mut self.frame);
        let mut out = self.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
        out.textures_delta.clear();
        out
    }

    pub fn frames(&mut self, n: usize) -> Duration {
        (0..n).map(|_| self.frame_with(vec![])).max().unwrap_or_default()
    }

    /// The controls there are, those scrolled out of view too, from the top down and left to right.
    pub fn controls(&mut self) -> Vec<Control> {
        self.ctx.enable_accesskit();
        let out = self.pass(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)), ..Default::default() });
        let Some(update) = out.platform_output.accesskit_update else { return vec![] };
        let mut all: Vec<Control> = update
            .nodes
            .iter()
            .filter_map(|(id, n)| {
                let b = n.bounds()?;
                let rect = egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32));
                Some(Control { id: *id, role: n.role(), rect, name: n.label().unwrap_or_default().to_string(), enabled: !n.is_disabled() })
            })
            .collect();
        all.sort_by(|a, b| (a.rect.top(), a.rect.left()).partial_cmp(&(b.rect.top(), b.rect.left())).unwrap_or(std::cmp::Ordering::Equal).then(a.id.0.cmp(&b.id.0)));
        all
    }

    /// Scroll control `id` into view; where it is then.
    fn scroll_to(&mut self, id: egui::accesskit::NodeId) -> Option<egui::Rect> {
        use egui::accesskit::{Action, ActionRequest, TreeId};
        self.frame_with(vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::ScrollIntoView, target_tree: TreeId::ROOT, target_node: id, data: None })]);
        self.frames(1);
        self.controls().into_iter().find(|c| c.id == id).map(|c| c.rect)
    }

    fn press(p: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }
    }

    /// A click; the longest frame.
    pub fn click(&mut self, p: egui::Pos2) -> Duration {
        let a = self.frame_with(vec![egui::Event::PointerMoved(p), Window::press(p, true)]);
        a.max(self.frame_with(vec![Window::press(p, false)])).max(self.frames(1))
    }

    /// A drag from `p` by `d`; the longest frame.
    pub fn drag(&mut self, p: egui::Pos2, d: egui::Vec2) -> Duration {
        let mut worst = self.frame_with(vec![egui::Event::PointerMoved(p), Window::press(p, true)]);
        for k in 1..=4 {
            worst = worst.max(self.frame_with(vec![egui::Event::PointerMoved(p + d * (k as f32 / 4.0))]));
        }
        worst.max(self.frame_with(vec![Window::press(p + d, false)])).max(self.frames(1))
    }

    /// A click on the number box at `p`, and `text` typed over its value; the longest frame.
    fn type_over(&mut self, p: egui::Pos2, text: &str) -> Duration {
        let enter = |pressed| egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: Default::default() };
        let a = self.click(p);
        a.max(self.frame_with(vec![egui::Event::Text(text.into())])).max(self.frame_with(vec![enter(true), enter(false)])).max(self.frames(1))
    }

    /// Use `c`, now at `rect`, as a person does, one way after the other until `state` changes: a slider
    /// and a number box are dragged up and down, a number box typed in, a switch clicked. The longest
    /// frame of each way tried.
    fn use_control(&mut self, c: &Control, rect: egui::Rect, state: impl Fn(&Window) -> String) -> Vec<Duration> {
        use egui::accesskit::Role;
        let (before, at) = (state(self), rect.center());
        let by = egui::vec2(rect.width().max(40.0) * 0.3, -20.0);
        let ways = match c.role {
            Role::Slider => 2,
            Role::SpinButton => 4,
            _ => 1,
        };
        let mut took = vec![];
        for way in 0..ways {
            took.push(match (c.role, way) {
                (Role::Slider | Role::SpinButton, 0) => self.drag(at, by),
                (Role::Slider | Role::SpinButton, 1) => self.drag(at, -by),
                (Role::SpinButton, _) => self.type_over(at, if way == 2 { "1" } else { "2" }),
                _ => self.click(at),
            });
            if state(self) != before {
                break;
            }
        }
        took
    }
}

/// A simulated output device rendering the engine's sound in real time (as the output callback
/// does: the engine's lock within its wait, then `Shared::render`), on its own thread; its block
/// times against their deadline and the blocks it found no lock for.
struct SimOutput {
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<(Vec<u32>, usize, usize)>>,
}

impl SimOutput {
    fn start(shared: Arc<Mutex<crate::engine::Shared>>, rate: u32, frames: usize) -> SimOutput {
        let stop = Arc::new(AtomicBool::new(false));
        let on = stop.clone();
        let handle = std::thread::spawn(move || {
            crate::engine::flush_denormals_to_zero();
            let period = Duration::from_secs_f64(frames as f64 / rate as f64);
            let (mut ns, mut missed, mut bad) = (Vec::new(), 0usize, 0usize);
            let t0 = Instant::now();
            let mut k = 0u32;
            while !on.load(Ordering::Relaxed) {
                let due = t0 + period * k;
                while Instant::now() < due {
                    std::thread::sleep(Duration::from_micros(300));
                }
                k += 1;
                let Some(mut s) = crate::engine::lock_within(&shared, crate::engine::block_wait(frames, rate as f64)) else {
                    missed += 1;
                    continue;
                };
                let started = Instant::now();
                s.render(frames);
                ns.push(started.elapsed().as_nanos().min(u32::MAX as u128) as u32);
                bad += s.scratch.iter().flatten().filter(|v| !v.is_finite()).count();
            }
            (ns, missed, bad)
        });
        SimOutput { stop, handle: Some(handle) }
    }

    fn finish(mut self) -> (Vec<u32>, usize, usize) {
        self.stop.store(true, Ordering::Relaxed);
        self.handle.take().and_then(|h| h.join().ok()).unwrap_or_default()
    }
}

/// What driving the effect windows showed: how many controls were used and changed their slot, and
/// those that changed nothing, or whose change did not stick, was not undone or not redone.
#[derive(Default)]
struct Driven {
    used: usize,
    changed: usize,
    idle: Vec<String>,
    unstuck: Vec<String>,
    undo: Vec<String>,
    redo: Vec<String>,
    frame_ns: Vec<u32>,
}

impl Driven {
    /// The window of effect `e`, alone in rack `t`: each control of it used on the effect as it comes,
    /// then Undo and Redo. `state` tells what the window sets.
    fn window(&mut self, w: &mut Window, t: crate::rack::RackTarget, e: &Effect, state: impl Fn(&Window) -> String) {
        let slot = EffectSlot::new(e.clone());
        w.app.rack_set(t, vec![slot.clone()], None);
        w.app.rack_window = None;
        w.frames(1);
        let base: std::collections::HashSet<_> = w.controls().into_iter().map(|c| c.id).collect();
        w.app.rack_window = Some((t, 0));
        w.frames(2);
        let mine: Vec<Control> = w.controls().into_iter().filter(|c| !base.contains(&c.id) && c.enabled && c.sets_a_value()).collect();
        let ctx = w.ctx.clone();
        for (k, c) in mine.iter().enumerate() {
            w.app.rack_set(t, vec![slot.clone()], None);
            w.frames(1);
            let name = format!("{} (control {} of {}: {:?} {:?})", e.name(), k + 1, mine.len(), c.role, c.name);
            self.used += 1;
            let before = state(w);
            let Some(rect) = w.scroll_to(c.id) else {
                self.idle.push(name);
                continue;
            };
            let took = w.use_control(c, rect, &state);
            self.frame_ns.extend(took.iter().map(|d| d.as_nanos().min(u32::MAX as u128) as u32));
            let after = state(w);
            if after == before {
                self.idle.push(name);
                continue;
            }
            self.changed += 1;
            w.frames(5);
            if state(w) != after {
                self.unstuck.push(name.clone());
            }
            let _ = w.app.exec("edit.undo", &ctx);
            w.frames(2);
            if state(w) != before {
                self.undo.push(name.clone());
            }
            let _ = w.app.exec("edit.redo", &ctx);
            w.frames(2);
            if state(w) != after {
                self.redo.push(name);
            }
        }
        w.app.rack_window = None;
    }
}

/// C1: every built-in effect's window of the Effects Rack, each of its controls used while the file
/// plays through it: each changes its slot, the change sticks, Undo and Redo restore it, nothing
/// panics, and the frames and the sound keep time.
pub fn part_c_panels(sc: &Scale) -> Vec<Row> {
    let rate = 48_000u32;
    let mut w = Window::new(rate);
    let Some(id) = w.app.current else { return vec![row("C", "C1 effect panels", Verdict::Problem, "no demonstration file")] };
    let t = crate::rack::RackTarget::File(id);
    w.app.play();
    let (shared, _) = w.app.engine.shared_state();
    let out = SimOutput::start(shared, rate, 512);
    let effects = builtin_effects();
    let n_fx = sc.ui_effects.unwrap_or(effects.len()).min(effects.len());
    let (mut seen, mut panics) = (Driven::default(), vec![]);
    for e in effects.iter().take(n_fx) {
        let drive = std::panic::AssertUnwindSafe(|| seen.window(&mut w, t, e, |w| whole_slot(w, t)));
        if std::panic::catch_unwind(drive).is_err() {
            panics.push(e.name().to_string());
        }
    }
    let (mut ons, missed, bad) = out.finish();
    let audio = timing(&mut ons, Duration::from_secs_f64(512.0 / rate as f64));
    let frames_t = timing(&mut seen.frame_ns, Duration::from_millis(16));
    let names = |v: &[String]| if v.is_empty() { "none".to_string() } else { v.join(", ") };
    vec![
        row(
            "C",
            format!("C1 {n_fx} effect panels: {} sliders and switches driven while the file plays", seen.used),
            if panics.is_empty() && seen.unstuck.is_empty() && seen.idle.is_empty() { Verdict::Ok } else { Verdict::Problem },
            format!("{} changed the effect or its mix; changed nothing: {}; changes that did not stick: {}; panics: {}", seen.changed, names(&seen.idle), names(&seen.unstuck), names(&panics)),
        ),
        row(
            "C",
            "C1 Undo and Redo of effect panel changes (a file's rack)",
            if seen.undo.is_empty() && seen.redo.is_empty() { Verdict::Ok } else { Verdict::Problem },
            format!("of the {} changes, Undo did not restore those in: {}; Redo did not: {}", seen.changed, names(&seen.undo), names(&seen.redo)),
        ),
        row(
            "C",
            "C1 frame times while dragging (longest frame of each interaction)",
            if frames_t.max_us > 250_000.0 { Verdict::Problem } else { Verdict::Info },
            format!("{}; slowest {:.0} ms", frames_t.text().replace("calls", "interactions"), frames_t.max_us / 1e3),
        ),
        row(
            "C",
            "C1 the sound while the panels are driven (simulated output, 512 frames at 48 kHz)",
            if missed > 0 || bad > 0 || audio.over > 0 { Verdict::Problem } else { Verdict::Ok },
            format!("{}; {missed} blocks found no lock (played as a fade to silence); {bad} NaN/inf samples", audio.text()),
        ),
    ]
}

/// The first slot of rack `t`, with its mix and its switch.
fn whole_slot(w: &Window, t: crate::rack::RackTarget) -> String {
    w.app.rack_get(t).and_then(|r| r.1.first().and_then(|s| serde_json::to_string(s).ok())).unwrap_or_default()
}

/// A test clip: the fixture's pictures repeated to `secs` (H.264, 160×96), or a DNxHR clip of
/// `w`×`h` encoded here. Written under `dir`.
pub(crate) fn make_clip(dir: &Path, long_secs: f64, hd: Option<(u32, u32, f64)>) -> Result<PathBuf, String> {
    use craft_media::isobmff;
    let _ = std::fs::create_dir_all(dir);
    match hd {
        None => {
            let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("video").join("h264-aac.mp4");
            let src = craft_media::FileReader::open(&fixture).map_err(|e| e.to_string())?;
            let file = isobmff::open(&src).map_err(|e| e.to_string())?;
            let vi = file.tracks.iter().position(|t| t.kind == isobmff::TrackKind::Video).ok_or("no picture")?;
            let vt = &file.tracks[vi];
            let span: u64 = vt.samples.iter().map(|s| s.duration as u64).sum::<u64>().max(1);
            let loops = ((long_secs * vt.timescale as f64) / span as f64).ceil().max(1.0) as usize;
            let out = dir.join("long.mp4");
            let f = std::fs::File::create(&out).map_err(|e| e.to_string())?;
            let mut w = isobmff::Mp4Writer::new(f, isobmff::WriterOptions::new(isobmff::Brand::Mp4)).map_err(|e| e.to_string())?;
            let tr = w.add_track(isobmff::TrackConfig::new(vt.entries[0].clone(), vt.timescale)).map_err(|e| e.to_string())?;
            let samples: Vec<Vec<u8>> = (0..vt.samples.len()).map(|i| file.read_sample(&src, vi, i).unwrap_or_default()).collect();
            for _ in 0..loops {
                for (s, data) in vt.samples.iter().zip(&samples) {
                    let cto = i32::try_from(s.pts.saturating_sub(s.dts)).unwrap_or(0);
                    w.write_sample(tr, isobmff::WriteSample { data, duration: s.duration, composition_offset: cto, is_sync: s.is_sync }).map_err(|e| e.to_string())?;
                }
            }
            w.finish().map_err(|e| e.to_string())?;
            Ok(out)
        }
        Some((wd, ht, secs)) => {
            use craft_video::dnx;
            let fps = 25u32;
            let mut enc = dnx::Encoder::new(dnx::Profile::Lb, wd, ht).map_err(|e| e.to_string())?;
            let out = dir.join(format!("hd-{wd}x{ht}.mov"));
            let f = std::fs::File::create(&out).map_err(|e| e.to_string())?;
            let mut w = isobmff::Mp4Writer::new(f, isobmff::WriterOptions::new(isobmff::Brand::Mov)).map_err(|e| e.to_string())?;
            let four = isobmff::FourCc(*b"AVdh");
            let entry = isobmff::SampleEntry::video(four, isobmff::CodecConfig::Dnx { fourcc: four }, wd as u16, ht as u16);
            let tr = w.add_track(isobmff::TrackConfig::new(entry, fps)).map_err(|e| e.to_string())?;
            let n = (secs * fps as f64) as u32;
            let mut frame = dnx::Frame::new(wd, ht, enc.config().chroma(), 8, false);
            for k in 0..n {
                // a moving bar over a gradient, so each picture differs
                for y in 0..ht as usize {
                    for x in 0..wd as usize {
                        let bar = ((x as u32 + k * 16) % wd) < wd / 10;
                        frame.y[y * wd as usize + x] = if bar { 235 } else { (16 + (x * 200 / wd as usize)) as u16 };
                    }
                }
                for v in frame.cb.iter_mut().chain(frame.cr.iter_mut()) {
                    *v = 128;
                }
                let data = enc.encode(&frame).map_err(|e| e.to_string())?;
                w.write_sample(tr, isobmff::WriteSample { data: &data, duration: 1, composition_offset: 0, is_sync: true }).map_err(|e| e.to_string())?;
            }
            w.finish().map_err(|e| e.to_string())?;
            Ok(out)
        }
    }
}

/// How the playhead moves in a playback run.
#[derive(Clone, Copy, Debug)]
enum Playhead {
    Speed(f64),
    /// Dragged back and forth, as a scrub.
    Scrub,
    /// Jumps to another place every half second.
    Seek,
}

/// Play `path` for `secs` of real time with the playhead moving as `how`, as the Video panel
/// does: frames advanced at 60 a second, the stream started again when it no longer serves the
/// playhead. Counts frames shown, frames skipped, restarts and how far the picture lags.
fn play_video(path: &Path, secs: f64, how: Playhead) -> Result<String, String> {
    let m = crate::movie::Movie::open(path).map_err(|e| e.to_string())?;
    let info = crate::video::VideoInfo { duration: m.duration, width: m.width, height: m.height, fps: m.fps };
    let frame_dur = 1.0 / info.fps.max(1.0);
    let mut t = 0.0f64;
    let mut stream = crate::video::PlayStream::launch(path, t, &info, false, 1280, info.fps, None);
    let (mut shown, mut skipped, mut restarts) = (0usize, 0usize, 0usize);
    let mut lags: Vec<f64> = Vec::new();
    let mut last_time: Option<f64> = None;
    let start = Instant::now();
    let mut tick = 0u64;
    let mut seed = 7u32;
    while start.elapsed().as_secs_f64() < secs {
        std::thread::sleep(Duration::from_millis(16));
        tick += 1;
        let now = start.elapsed().as_secs_f64();
        t = match how {
            Playhead::Speed(s) => (now * s) % info.duration.max(1.0),
            Playhead::Scrub => (info.duration * 0.5 + (now * 3.0).sin() * 2.0).clamp(0.0, info.duration),
            Playhead::Seek => {
                if tick.is_multiple_of(30) {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (seed >> 8) as f64 / (1u32 << 24) as f64 * info.duration * 0.9
                } else {
                    (t + 0.016).min(info.duration)
                }
            }
        };
        if !stream.serves(path, t) {
            restarts += 1;
            stream = crate::video::PlayStream::launch(path, t, &info, false, 1280, info.fps, None);
            last_time = None;
        }
        if stream.advance(t) {
            shown += 1;
            if let Some(c) = &stream.current {
                if let Some(p) = last_time
                    && matches!(how, Playhead::Speed(_))
                    && c.time > p
                {
                    skipped += (((c.time - p) / frame_dur).round() as usize).saturating_sub(1);
                }
                last_time = Some(c.time);
            }
        }
        if stream.current.is_some() {
            lags.push(stream.behind(t));
        }
    }
    lags.sort_by(f64::total_cmp);
    let p = |q: f64| lags.get(((lags.len() as f64 * q) as usize).min(lags.len().saturating_sub(1))).copied().unwrap_or(f64::NAN);
    Ok(format!(
        "{}×{} at {:.0} fps: {shown} frames shown, {skipped} skipped, {restarts} restarts; picture behind the playhead: median {:.0} ms, 99% {:.0} ms",
        info.width,
        info.height,
        info.fps,
        p(0.5) * 1e3,
        p(0.99) * 1e3
    ))
}

/// C2: video playback with the playhead at several speeds, scrubbed and seeking, on a long clip
/// and a high-resolution one generated here.
pub fn part_c_video(sc: &Scale, dir: &Path) -> Vec<Row> {
    let mut rows = Vec::new();
    let clips = [("long clip", make_clip(dir, sc.video_long_secs, None)), ("high-resolution clip", make_clip(dir, 0.0, Some(sc.video_hd)))];
    let run_secs = if sc.channels >= 64 { 6.0 } else { 0.2 };
    for (what, clip) in clips {
        let path = match clip {
            Ok(p) => p,
            Err(e) => {
                rows.push(row("C", format!("C2 {what}"), Verdict::Problem, format!("could not be made: {e}")));
                continue;
            }
        };
        for how in [Playhead::Speed(1.0), Playhead::Speed(2.0), Playhead::Speed(0.5), Playhead::Scrub, Playhead::Seek] {
            let case = format!("C2 {what}, playhead {how:?}");
            match play_video(&path, run_secs, how) {
                Ok(r) => rows.push(row("C", case, Verdict::Info, r)),
                Err(e) => rows.push(row("C", case, Verdict::Problem, e)),
            }
        }
        let _ = std::fs::remove_file(&path);
    }
    rows
}

// ------------------------------------------------------------------------------------------
// The run.

/// Where the big files go: `../AudioCraft-build/stress` beside the project when run from it,
/// else the temporary folder.
pub fn work_dir() -> PathBuf {
    let here = std::env::current_dir().unwrap_or_default();
    let beside = here.parent().map(|p| p.join("AudioCraft-build"));
    match beside.filter(|b| b.is_dir() && here.join("Cargo.toml").is_file()) {
        Some(b) => b.join("stress"),
        None => std::env::temp_dir().join(format!("audiocraft-stress-{}", std::process::id())),
    }
}

/// A named part of the run.
type Step<'a> = (&'a str, Box<dyn Fn() -> Vec<Row> + 'a>);

/// Every part at `sc`, big files under `dir`.
pub fn run_parts(sc: &Scale, dir: &Path, progress: &dyn Fn(&str)) -> Vec<Row> {
    let mut rows = Vec::new();
    let steps: Vec<Step<'_>> = vec![
        ("A1 recording in real time", Box::new(|| part_a_realtime(sc))),
        ("A2 stalls", Box::new(|| part_a_stalls(sc))),
        ("A3 several devices", Box::new(|| part_a_devices(sc))),
        ("A4 long take", Box::new(|| part_a_long(sc))),
        ("A5 saving", Box::new(|| part_a_save(sc, dir))),
        ("B1 effect costs", Box::new(|| part_b_cost(sc))),
        ("B2 session", Box::new(|| part_b_session(sc))),
        ("B3 automation sweep", Box::new(|| part_b_automation(sc))),
        ("B4 changes not applied", Box::new(part_b_errors)),
        ("B5 rebuilds under load", Box::new(|| part_b_rebuilds(sc))),
        ("C1 effect panels", Box::new(|| part_c_panels(sc))),
        ("C2 video", Box::new(|| part_c_video(sc, dir))),
    ];
    for (name, f) in steps {
        progress(name);
        let t = Instant::now();
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        match got {
            Ok(r) => rows.extend(r),
            Err(_) => rows.push(row("-", name.to_string(), Verdict::Problem, "the case panicked")),
        }
        progress(&format!("  {name}: {:.1} s", t.elapsed().as_secs_f64()));
    }
    let _ = std::fs::remove_dir_all(dir);
    rows
}

/// The table as Markdown.
pub fn markdown(rows: &[Row], machine: &str) -> String {
    let mut md = format!("# AudioCraft stress test\n\n{machine}.\n\n| Part | Case | Verdict | Result |\n|---|---|---|---|\n");
    for r in rows {
        md.push_str(&format!("| {} | {} | {} | {} |\n", r.part, r.case.replace('|', "/"), r.verdict.word(), r.result.replace('|', "/")));
    }
    md
}

/// The rows tab-separated: part, case, verdict, result.
pub fn tsv(rows: &[Row]) -> String {
    rows.iter().map(|r| format!("{}\t{}\t{}\t{}\n", r.part, r.case, r.verdict.word(), r.result.replace(['\t', '\n'], " "))).collect()
}

/// Settings, recent files and downloads of this run go to a folder of its own (`home`), never
/// the person's; no plug-ins are scanned. Before any thread starts.
fn private_home(home: &Path) {
    let _ = std::fs::create_dir_all(home);
    // SAFETY: called first thing in `run`, before this process starts any thread of its own
    // (the stress mode never opens the window), so nothing reads the environment meanwhile
    unsafe {
        for k in ["APPDATA", "LOCALAPPDATA", "HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME"] {
            std::env::set_var(k, home);
        }
        std::env::set_var("AUDIOCRAFT_NO_PLUGIN_SCAN", "1");
    }
}

/// `audiocraft --stress [OUT]`: run every part, print the table, write `OUT.md` and `OUT.tsv`.
pub fn run(out: Option<&Path>) -> Result<String, String> {
    let dir = work_dir();
    private_home(&dir.join("home"));
    crate::alloc_count::enable();
    let machine = format!(
        "{}, {} logical processors, {} free memory",
        crate::bench::machine(),
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1),
        gb(crate::sysinfo::available_memory().unwrap_or(0) as f64)
    );
    let rows = run_parts(&Scale::full(), &dir, &|s| eprintln!("stress: {s}"));
    let md = markdown(&rows, &machine);
    if let Some(out) = out {
        crate::audio::write_atomic(&crate::bench::with_suffix(out, "md"), md.as_bytes())?;
        crate::audio::write_atomic(&crate::bench::with_suffix(out, "tsv"), tsv(&rows).as_bytes())?;
    }
    Ok(md)
}

#[cfg(test)]
mod tests {
    //! Short versions of each part: what they check is exactness, allocations, reporting and
    //! correct answers, never timings (a busy machine must not fail them).
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ac-stress-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    /// The built-in effect `name` and the range of its setting `path`.
    fn effect_and_range(name: &str, path: &str) -> (Effect, f32, f32) {
        let e = builtin_effects().into_iter().find(|e| e.name() == name).unwrap_or_else(|| panic!("{name}"));
        let (_, _, _, lo, hi) = e.auto_params().into_iter().find(|p| p.0 == path).unwrap_or_else(|| panic!("{name} {path}"));
        (e, lo, hi)
    }

    /// The code names each sample exactly, and a sample out of place is told apart.
    #[test]
    fn the_coded_signal_finds_every_kind_of_fault() {
        for (c, n) in [(0usize, 0u64), (63, 131_071), (17, 65_536), (5, 1_000_003)] {
            assert_eq!(decode(code(c, n)), Some((c, n & 0x1FFFF)));
            assert!(code(c, n).abs() <= 0.5);
        }
        let good: Vec<Vec<f32>> = (0..2).map(|c| (0..100).map(|i| code(c, i)).collect()).collect();
        assert!(check_take(&good, &[0, 1], 0, 100).exact());
        let mut bad = good.clone();
        bad[0].remove(10); // a dropped sample shifts the rest
        bad[0].push(0.0);
        bad[1][50] = code(0, 50); // another channel's
        bad[1][60] = 0.0;
        let e = check_take(&bad, &[0, 1], 0, 100);
        assert!(e.dropped > 0 && e.swapped == 1 && e.silent >= 2, "{e:?}");
    }

    /// Part A, short: the recording path is exact and allocates nothing in the callback; a
    /// stalled interface's lock costs samples that are silence in place and reported; several
    /// devices stay exact against their own counts; a long take and the save formats read back.
    #[test]
    fn part_a_short() {
        let sc = Scale::short();
        let plan = RecPlan { rate: sc.rate, frames: 32, secs: sc.rt_secs, devices: vec![main_device(sc.channels)], helper: true, top_up: true, hold: None, lead_out_frames: 480 };
        let r = record(&plan).expect("recorded");
        let take = r.take.expect("a take");
        let cut = 480;
        assert_eq!(take.frames() as u64, r.delivered[0] - cut, "cut_lead took the count-in");
        assert!(check_take(&take.ch, &[0, 1, 2, 3], cut, take.frames()).exact(), "bit-exact");
        assert_eq!(r.allocs[0], 0, "no allocation in the callback");
        assert!(!r.overrun_reported);
        // the interface holding the engine's lock a moment: the input keeps its blocks and
        // writes them when it has the lock again, nothing lost (ISSUES #796)
        let plan = RecPlan { hold: Some((0.1, Duration::from_millis(80))), lead_out_frames: 0, frames: 64, ..plan };
        let r = record(&plan).expect("recorded");
        let take = r.take.expect("a take");
        let e = check_take(&take.ch, &[0, 1, 2, 3], 0, r.delivered[0] as usize);
        assert!(e.exact() && !r.overrun_reported, "a short hold costs nothing: {e:?}");
        // past the ring's room: lost samples are silence in place, and reported
        let ring = crate::engine::InputState::new(4, sc.rate as f64).room_frames() as f64 / sc.rate as f64;
        let plan = RecPlan { hold: Some((0.1, Duration::from_secs_f64(ring + 0.2))), secs: ring + 0.4, ..plan };
        let r = record(&plan).expect("recorded");
        let take = r.take.expect("a take");
        let e = check_take(&take.ch, &[0, 1, 2, 3], 0, r.delivered[0] as usize);
        assert!(e.silent > 0 && e.wrong == e.silent, "lost samples silent in place: {e:?}");
        assert!(r.overrun_reported, "and reported");
        // three devices
        let rows = part_a_devices(&sc);
        assert_eq!(rows[0].verdict, Verdict::Ok, "{rows:?}");
        // ISSUES #797: an extra device 5000 ppm fast is resampled to the main clock: each sample
        // at its own time, the end lined up (cut at the end, its last 192 frames were off)
        let devices = vec![main_device(2), SimDevice { first: 2, chans: 2, clock: 1.005, main: false }];
        let plan = RecPlan { devices, secs: 1.0, frames: 64, hold: None, lead_out_frames: 0, ..plan.clone() };
        let r = record(&plan).expect("recorded");
        let take = r.take.expect("a take");
        let (n, m) = (take.frames(), r.delivered[1] as usize);
        assert!(m > n + 20, "(the extra device ran fast: {m} against {n})");
        assert!(check_take(&take.ch[..2], &[0, 1], 0, n).exact(), "the main device exact");
        let (checked, ok, end) = check_follow(&take.ch[2..], &[2, 3], 1.005, n, m, 4);
        assert!(ok as f64 >= checked as f64 * 0.999 && end <= 4.0, "followed: {ok} of {checked}, the end {end} frames off");
        let rows = part_a_long(&sc);
        assert_eq!(rows[0].verdict, Verdict::Ok, "{rows:?}");
        let rows = part_a_save(&sc, &dir("save"));
        assert!(rows.iter().all(|r| r.verdict != Verdict::Problem), "{rows:?}");
        assert!(rows.iter().any(|r| r.case.contains("mp3") && r.result.contains("refused")), "four channels of MP3 are refused with a message");
    }

    /// ISSUES #801: delay times, a chorus's depth, a reverb's pre-delay and the Center Channel
    /// Extractor's settings, moved every block, glide: no jump between neighbouring samples more
    /// than three times the largest the effect makes held still at either end of the range.
    #[test]
    fn issue801_moved_delays_glide() {
        crate::engine::flush_denormals_to_zero();
        let cases = [
            ("Delay", "time_ms"),
            ("Chorus", "depth_ms"),
            ("Flanger", "depth_ms"),
            ("Analog Delay", "time_ms"),
            ("Analog Delay", "spread_ms"),
            ("Echo", "left_ms"),
            ("Studio Reverb", "predelay_ms"),
            ("Full Reverb", "predelay_ms"),
            ("Surround Reverb", "predelay_ms"),
            ("Center Channel Extractor", "hi_hz"),
            ("Center Channel Extractor", "level_db"),
        ];
        let mut bad = Vec::new();
        for (name, path) in cases {
            let (e, lo, hi) = effect_and_range(name, path);
            let held = [lo, hi].iter().map(|v| rel_step(&auto_render(&e, path, lo, hi, Move::Hold(*v), 48_000, 0.6).out).1).fold(0.01f32, f32::max);
            let (step, rel) = rel_step(&auto_render(&e, path, lo, hi, Move::Smooth, 48_000, 0.6).out);
            if step > 0.05 && rel > 3.0 * held {
                bad.push(format!("{name} {path}: {:.0}% (held {:.0}%)", rel * 100.0, held * 100.0));
            }
        }
        assert!(bad.is_empty(), "moved each block, these jump: {bad:?}");
    }

    /// ISSUES #810: a chorus's or flanger's depth, or the Center Channel's level, that jumps (lowest and highest every 100 ms)
    /// glides there. Measured by the output's largest second difference (how sharply it bends
    /// from one sample to the next), which a moving sweep barely changes and a jump in a delay's
    /// read position or a gain shows at once: within three times the one the effect makes held
    /// at either end (#801's sample-to-sample measure could not tell a jump from the chorus's and
    /// flanger's own sweep).
    #[test]
    fn issue810_a_jumping_depth_or_level_glides() {
        crate::engine::flush_denormals_to_zero();
        let bend = |out: &[Vec<f32>]| {
            let peak = out.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs())).max(1e-6);
            out.iter().map(|c| c.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0f32, f32::max)).fold(0.0f32, f32::max) / peak
        };
        let cases = [
            ("Chorus", "depth_ms"),
            ("Flanger", "depth_ms"),
            ("Center Channel Extractor", "level_db"),
        ];
        let mut bad = Vec::new();
        for (name, path) in cases {
            let (e, lo, hi) = effect_and_range(name, path);
            let held = [lo, hi].iter().map(|v| bend(&auto_render(&e, path, lo, hi, Move::Hold(*v), 48_000, 0.6).out)).fold(1e-4f32, f32::max);
            let jumped = bend(&auto_render(&e, path, lo, hi, Move::Jumps, 48_000, 0.6).out);
            if jumped > 3.0 * held {
                bad.push(format!("{name} {path}: {:.1}% (held {:.1}%)", jumped * 100.0, held * 100.0));
            }
        }
        assert!(bad.is_empty(), "these jump instead of gliding: {bad:?}");
    }

    /// Part B, short: effect costs, a small session through the live path, the automation
    /// sweep on a few effects, and a lane that can't be applied.
    #[test]
    fn part_b_short() {
        let sc = Scale::short();
        let rows = part_b_cost(&sc);
        assert!(!rows[0].result.contains("NaN or infinite"), "{rows:?}");
        let rows = part_b_session(&sc);
        assert!(rows[0].result.contains("0 NaN/inf"), "{rows:?}");
        let rows = part_b_automation(&sc);
        assert_eq!(rows[0].verdict, Verdict::Ok, "no NaN, inf or subnormal: {rows:?}");
        let rows = part_b_errors();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].verdict, Verdict::Ok, "the lane is marked and named (ISSUES #802): {rows:?}");
        let rows = part_b_session(&sc);
        assert!(rows[0].result.contains(" 0 allocations on the audio thread and its track workers"), "{rows:?}");
    }

    /// ISSUES #1012: the same controls of the effect windows are used each time, all of them (the Mix at
    /// the bottom too, and those scrolled out of view), and one that does nothing is named.
    #[test]
    fn issue1012_every_control_of_an_effect_window_is_used() {
        let mut w = Window::new(48_000);
        let t = crate::rack::RackTarget::File(w.app.current.expect("a file"));
        let many = builtin_effects().into_iter().max_by_key(|e| e.auto_params().len()).expect("an effect");
        let run = |w: &mut Window, state: &dyn Fn(&Window) -> String| {
            let mut d = Driven::default();
            d.window(w, t, &many, state);
            d
        };
        let (a, b) = (run(&mut w, &|w| whole_slot(w, t)), run(&mut w, &|w| whole_slot(w, t)));
        assert!(a.used > 12 && a.changed == a.used, "{}: {} of {} changed it, not {:?}", many.name(), a.changed, a.used, a.idle);
        assert_eq!((a.used, a.changed), (b.used, b.changed));
        // the Mix made to do nothing: its slider and its number box are named
        let c = run(&mut w, &|w| {
            let mut r = w.app.rack_get(t).expect("the rack").1;
            r[0].mix = 1.0;
            serde_json::to_string(&r).expect("writes")
        });
        assert_eq!((c.used, c.idle.len()), (a.used, 2), "{:?}", c.idle);
    }

    /// Part C, short: two effect panels driven while the file plays (changes stick, nothing
    /// panics), and video playback of a generated long clip and a small DNxHR clip.
    #[test]
    fn part_c_short() {
        let sc = Scale::short();
        let rows = part_c_panels(&sc);
        assert!(rows[0].result.contains("panics: none"), "{rows:?}");
        assert_eq!((rows[0].verdict, rows[1].verdict), (Verdict::Ok, Verdict::Ok), "{rows:?}");
        let rows = part_c_video(&sc, &dir("video"));
        assert!(rows.iter().all(|r| r.verdict != Verdict::Problem), "{rows:?}");
        assert!(rows.iter().any(|r| r.result.contains("frames shown")), "{rows:?}");
    }
}
