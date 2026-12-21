//! Speed measurements of the effects and the offline work, the same on every system, so a
//! Windows and a Linux build can be compared: `audiocraft --bench out` writes `out.md` (a
//! table) and `out.tsv` (for `scripts/compare-bench.py`).

/// One measured job: what it is, whose code it is, how long it ran and how long it took to set
/// up (milliseconds).
pub struct Row {
    pub name: String,
    pub from: String,
    pub ran_ms: f64,
    pub built_ms: f64,
}

/// 10 s of a stereo test signal at 48 kHz: two tones and a little noise.
fn signal(n: usize) -> Vec<Vec<f32>> {
    (0..2)
        .map(|c| {
            (0..n)
                .map(|i| (i as f32 * (0.031 + c as f32 * 0.007)).sin() * 0.4 + ((i * 7919) % 1000) as f32 / 5000.0 - 0.1)
                .collect()
        })
        .collect()
}

/// Every built-in effect playing 10 s of stereo at 48 kHz in 512-frame buffers, as the audio
/// thread hands them over: the best of three runs each, slowest first.
pub fn effects() -> Vec<Row> {
    let rate = 48000.0f32;
    let n = 480_000usize;
    let src = signal(n);
    let mut effects: Vec<(String, String, crate::dsp::Effect)> = crate::dsp::Effect::all_defaults()
        .into_iter()
        .map(|e| (e.name().to_string(), "AudioCraft".to_string(), e))
        .collect();
    let rooms = ["Small Room", "Medium Hall", "Large Hall", "Plate", "Cathedral"];
    for (kind, room) in rooms.iter().enumerate() {
        effects.push((format!("Convolution Reverb: {room}"), "AudioCraft".into(), crate::dsp::Effect::ConvolutionReverb { kind: kind as u8, mix: 0.4 }));
    }
    for entry in crate::plugins::builtin_list() {
        effects.push((entry.name.to_string(), format!("{} ({})", entry.vendor, entry.id), crate::plugins::effect_for(&entry)));
    }
    let mut rows = Vec::new();
    for (name, from, e) in effects {
        let (mut ran, mut built) = (f64::MAX, f64::MAX);
        for _ in 0..3 {
            let t0 = std::time::Instant::now();
            let mut p = e.make(rate);
            built = built.min(t0.elapsed().as_secs_f64() * 1000.0);
            let t1 = std::time::Instant::now();
            let mut at = 0;
            while at < n {
                let m = 512.min(n - at);
                let mut b: Vec<Vec<f32>> = src.iter().map(|c| c[at..at + m].to_vec()).collect();
                p.process(&mut b);
                at += m;
            }
            ran = ran.min(t1.elapsed().as_secs_f64() * 1000.0);
        }
        rows.push(Row { name, from, ran_ms: ran, built_ms: built });
    }
    rows.sort_by(|a, b| b.ran_ms.total_cmp(&a.ran_ms));
    rows
}

/// The offline work on 15 s of stereo (best of three): stretch, pitch shift and resampling
/// (these use every core), and the waveform peaks drawn after every edit.
pub fn offline() -> Vec<Row> {
    let rate = 48000u32;
    let n = rate as usize * 15;
    let d = crate::audio::AudioData { rate, ch: signal(n) };
    let best = |f: &dyn Fn()| {
        (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                f();
                t.elapsed().as_secs_f64() * 1000.0
            })
            .fold(f64::MAX, f64::min)
    };
    // the overview built after each edit, on a take long enough to be built in parts
    let long = crate::audio::AudioData { rate, ch: d.ch.iter().map(|c| c.iter().copied().cycle().take(n * 20).collect()).collect() };
    let row = |name: &str, ms: f64| Row { name: name.into(), from: "AudioCraft".into(), ran_ms: ms, built_ms: 0.0 };
    vec![
        row("Stretch 15 s to 200 %", best(&|| drop(crate::dsp::pv_stretch(&d, 2.0)))),
        row("Stretch 15 s to 50 %", best(&|| drop(crate::dsp::pv_stretch(&d, 0.5)))),
        row("Pitch shift 15 s by +7 semitones", best(&|| drop(crate::dsp::pitch_range(&d, 0, n, 7.0)))),
        row("Resample 15 s from 48 to 44.1 kHz", best(&|| drop(d.conform(44100, 2)))),
        row("Waveform peaks of 5 min", best(&|| drop(crate::audio::Peaks::build(&long)))),
    ]
}

/// What the measurements ran on: the system, the processor's cores and AudioCraft's version.
pub fn machine() -> String {
    format!(
        "AudioCraft {} on {} {} with {} cores ({} used for offline work)",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        crate::par::cores(),
        crate::par::threads()
    )
}

/// The rows as tab-separated lines: name, code, run ms, set-up ms.
pub fn tsv(rows: &[Row]) -> String {
    rows.iter().map(|r| format!("{}\t{}\t{:.1}\t{:.1}\n", r.name, r.from, r.ran_ms, r.built_ms)).collect()
}

/// The measurements as a Markdown page.
pub fn markdown(effects: &[Row], offline: &[Row]) -> String {
    let mut md = format!("# AudioCraft speed\n\n{}.\n\n", machine());
    md.push_str("## Effects\n\nEach effect plays 10 s of stereo at 48 kHz in 512-frame buffers (best of three runs). \"Real time\" is the share of one core it needs while playing.\n\n");
    md.push_str("| Effect | Code | ms / 10 s | Real time | Set-up (ms) |\n|---|---|---:|---:|---:|\n");
    for r in effects {
        md.push_str(&format!("| {} | {} | {:.1} | {:.2} % | {:.1} |\n", r.name, r.from, r.ran_ms, r.ran_ms / 100.0, r.built_ms));
    }
    md.push_str("\n## Offline work\n\nOn 15 s of stereo at 48 kHz (best of three runs).\n\n| Job | ms |\n|---|---:|\n");
    for r in offline {
        md.push_str(&format!("| {} | {:.1} |\n", r.name, r.ran_ms));
    }
    md
}

/// `out` with `.ext` added to its name as given: `with_extension` took `results-0.29.2`'s ".2"
/// for an extension and wrote `results-0.29.md`, which the next version overwrote (ISSUES #566).
pub fn with_suffix(out: &std::path::Path, ext: &str) -> std::path::PathBuf {
    let mut s = out.as_os_str().to_owned();
    s.push(".");
    s.push(ext);
    std::path::PathBuf::from(s)
}

/// `audiocraft --bench OUT`: measure, print the table, write `OUT.md` and `OUT.tsv`.
pub fn run(out: Option<&std::path::Path>) -> Result<String, String> {
    run_with(out, || (effects(), offline()))
}

/// `run` with the measuring given (the tests give rows made up, measuring takes minutes): the
/// table, and `OUT.md` and `OUT.tsv` written with the name kept as given (ISSUES #566).
pub(crate) fn run_with(out: Option<&std::path::Path>, measure: impl FnOnce() -> (Vec<Row>, Vec<Row>)) -> Result<String, String> {
    let (e, o) = measure();
    let md = markdown(&e, &o);
    if let Some(out) = out {
        let tsv = format!("# {}\n{}{}", machine(), tsv(&e), tsv(&o));
        crate::audio::write_atomic(&with_suffix(out, "md"), md.as_bytes())?;
        crate::audio::write_atomic(&with_suffix(out, "tsv"), tsv.as_bytes())?;
    }
    Ok(md)
}
