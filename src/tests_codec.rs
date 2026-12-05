//! Regression tests for reading audio files: they pin what the app's decoders produce, so a
//! change of codec library keeps every sample (lossless formats exactly, lossy formats within a
//! tolerance). The writers are pinned in `audio::codec_tests`.
//!
//! The files in `tests/fixtures` are our own: two sine tones (440 Hz left, 660 Hz right, 0.5 s,
//! 44.1 kHz) written by the bundled FFmpeg (see tests/fixtures/README.md).

use crate::audio::{self, LoadedFile};
use std::path::{Path, PathBuf};

const FRAMES: usize = 22_050;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join(name)
}

fn open(name: &str) -> LoadedFile {
    match audio::load(&fixture(name)) {
        Ok(f) => f,
        Err(e) => panic!("{name}: {e}"),
    }
}

/// The two tones as the fixtures hold them, before any rounding.
fn tone(c: usize, i: usize) -> f64 {
    let (f, a) = if c == 0 { (440.0, 0.5) } else { (660.0, 0.25) };
    // FFmpeg's sine source is at 1/8 of full scale
    a / 8.0 * (std::f64::consts::TAU * f * i as f64 / 44_100.0).sin()
}

/// The best normalised correlation of channel `c` of `f` with the tone, over shifts of up to
/// `max_lag` frames (lossy decoders may keep the encoder's start-up delay), and that shift.
fn best_match(f: &LoadedFile, c: usize, max_lag: usize) -> (f64, usize) {
    let x = &f.data.ch[c];
    let n = 8_000usize;
    let mut best = (f64::MIN, 0);
    for lag in 0..=max_lag {
        if lag + 4_000 + n > x.len() {
            break;
        }
        let (mut xy, mut xx, mut yy) = (0.0, 0.0, 0.0);
        for i in 4_000..4_000 + n {
            let a = x[i + lag] as f64;
            let b = tone(c, i);
            xy += a * b;
            xx += a * a;
            yy += b * b;
        }
        let r = xy / (xx.sqrt() * yy.sqrt()).max(1e-12);
        if r > best.0 {
            best = (r, lag);
        }
    }
    best
}

/// Lossless files decode bit-exactly: files holding the same integers give the same samples
/// whatever the container or codec, and each is the tone rounded to its bit depth.
#[test]
fn lossless_files_decode_exactly() {
    let s16 = open("s16.wav");
    let s24 = open("s24.wav");
    assert_eq!((s16.bits, s16.float), (16, false));
    assert_eq!((s24.bits, s24.float), (24, false));
    for f in [&s16, &s24] {
        assert_eq!((f.data.rate, f.data.channels(), f.data.frames()), (44_100, 2, FRAMES));
    }
    // the integers really are the tone at that depth
    for (f, step) in [(&s16, 1.0 / 32_768.0), (&s24, 1.0 / 8_388_608.0)] {
        for (c, ch) in f.data.ch.iter().enumerate().take(2) {
            for (i, v) in ch.iter().enumerate() {
                assert!(((*v as f64) / step).fract() == 0.0, "an integer sample");
                // FFmpeg's sine source is close to, not exactly, a mathematical sine
                let err = (*v as f64 - tone(c, i)).abs();
                assert!(err <= 3e-4, "ch {c} frame {i}: {err}");
            }
        }
    }
    assert_eq!(open("s16.aiff").data.ch, s16.data.ch, "16-bit AIFF");
    // CAF opens since craft-audio (symphonia as the app used it had no CAF reader)
    assert_eq!(open("tone.caf").data.ch, s16.data.ch, "16-bit PCM in CAF");
    for n in ["s16.flac", "s24.flac", "alac.m4a", "tone.mka"] {
        let f = open(n);
        assert_eq!((f.data.rate, f.data.frames()), (44_100, FRAMES), "{n}");
        assert_eq!(f.data.ch, s24.data.ch, "{n}: the same samples as the 24-bit WAV");
    }
    let f32 = open("f32.wav");
    assert_eq!((f32.bits, f32.float), (32, true));
    for c in 0..2 {
        for (i, v) in f32.data.ch[c].iter().enumerate() {
            assert!((*v as f64 - tone(c, i)).abs() <= 3e-4, "float ch {c} frame {i}");
            assert!((*v - s24.data.ch[c][i]).abs() <= 1.0 / 8_388_608.0, "float ch {c} frame {i}");
        }
    }
    let u8f = open("u8.wav");
    assert_eq!((u8f.bits, u8f.float), (8, false));
    for c in 0..2 {
        for (i, v) in u8f.data.ch[c].iter().enumerate() {
            assert_eq!((*v * 128.0).fract(), 0.0, "an 8-bit step");
            assert!((*v - s16.data.ch[c][i]).abs() <= 1.0 / 128.0, "ch {c} frame {i}");
        }
    }
}

/// Lossy files decode to the tones: the right rate and channels, about the right length, and
/// each channel matches its tone (after the encoder's start-up delay, where a decoder keeps it).
#[test]
fn lossy_files_decode_to_the_tones() {
    for n in ["tone.mp3", "tone.ogg", "tone.m4a"] {
        let f = open(n);
        assert_eq!((f.data.rate, f.data.channels()), (44_100, 2), "{n}");
        assert_eq!((f.bits, f.float), (32, true), "{n}");
        assert!(
            (FRAMES..=FRAMES + 2_200).contains(&f.data.frames()),
            "{n}: {} frames",
            f.data.frames()
        );
        for c in 0..2 {
            let (r, lag) = best_match(&f, c, 2_200);
            assert!(r > 0.99, "{n} ch {c}: correlation {r} at shift {lag}");
        }
    }
}

/// Saving replaces a file whole or not at all: the new bytes on success, nothing left beside
/// it, and on failure the old file untouched and an error naming the file.
#[test]
fn saving_replaces_a_file_whole_or_not_at_all() {
    let dir = std::env::temp_dir().join(format!("audiocraft-atomic-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dir");
    let p = dir.join("take.wav");
    audio::write_atomic(&p, b"first").expect("new file");
    audio::write_atomic(&p, b"second, longer").expect("replace");
    assert_eq!(std::fs::read(&p).expect("read"), b"second, longer");
    let names: Vec<String> = std::fs::read_dir(&dir)
        .expect("list")
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().to_string()))
        .collect();
    assert_eq!(names, vec!["take.wav".to_string()], "no staging file left beside it");
    // a folder that does not exist: an error that names the file, nothing written
    let missing = dir.join("no such folder").join("x.wav");
    let e = audio::write_atomic(&missing, b"x").expect_err("cannot write there");
    assert!(e.contains("x.wav"), "{e}");
    // a folder in the way of the file: the folder stays and the error says so
    let blocked = dir.join("blocked.wav");
    std::fs::create_dir_all(blocked.join("inside")).expect("dir");
    assert!(audio::write_atomic(&blocked, b"x").is_err());
    assert!(blocked.join("inside").is_dir());
    let _ = std::fs::remove_dir_all(&dir);
}
