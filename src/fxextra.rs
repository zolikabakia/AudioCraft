//! The "Classic" effects (1.6.0 called them "Extra"): AudioCraft's own effects as they sounded up to
//! 1.4.0, kept next to craft-libs' effects of the same kind. Classic is the older, original version;
//! every note says so, as the name does not.
//!
//! 1.5.0 moved the Effects menu onto craft-audio-dsp's effects (`fxcraft`). On 2026-12-29 the
//! person asked for the old ones back beside them ("can you add back the other effects but with
//! notes? like reverb extra?"): craft's keep their names and stay the default, and each old one
//! comes back as "<Name> Extra", with a short note on both saying how they differ. In 1.7.0 the
//! person renamed them "Classic" (the same day, before 1.6.0 was released): what a person sees
//! says "<Name> Classic"; what is stored keeps the 1.6.0 form (the `Extra` variant, the
//! `effect.<name>_extra` command ids), and "<Name> Extra" is still understood by scripts and the
//! assistant (`current_name`). **Both versions exist on purpose; neither is a leftover to
//! remove** (docs/CRAFT-LIBS.md).
//!
//! An Extra is `Effect::Extra(Box<Effect>)`: the counterpart's own settings (the same stored
//! form, the same automation paths) played by the 1.4.0 code below, which is that version's
//! code as it was (`tests/golden/extra-effects.json` holds its sound, rendered by 1.4.0). The
//! settings craft's effects have no place for (the Reverb's Width, the Tube-modeled Compressor's
//! Drive, the Guitar Suite's Tone, the Hiss Reduction's Above) are stored with the effect again
//! and kept when a session is saved, so "Use the Classic Version" finds them.

use crate::audio::{fit, undb};
use crate::dsp::{Biquad, BqState, EqBand, Effect, FilterKind, Processor};
use crate::dsp::{GlideLine, flush_denormal, glide, glide_coef, line_room, read_behind};
use crate::fx2::{coef, declick_with, ensure, frames};
use std::f32::consts::PI;

/// One pair: craft's effect and its Extra, with the note each shows (dialog, rack window, menu
/// tooltip). docs/CRAFT-LIBS.md lists the same notes (`the_notes_are_in_the_docs`).
pub struct ExtraInfo {
    /// The craft effect's name (`Effect::name`).
    pub base: &'static str,
    /// The Extra's name.
    pub extra: &'static str,
    /// On the Extra: how it differs from craft's effect.
    pub note: &'static str,
    /// On craft's effect: that the Extra is there, and what it has.
    pub base_note: &'static str,
}

const fn pair(base: &'static str, extra: &'static str, note: &'static str, base_note: &'static str) -> ExtraInfo {
    ExtraInfo { base, extra, note, base_note }
}

/// Every effect with an Extra, in the Effects menu's order. The level differences are those of
/// docs/CRAFT-LIBS.md's table (the golden test signal at the default settings).
pub const EXTRAS: &[ExtraInfo] = &[
    pair("Dynamics", "Dynamics Classic",
        "AudioCraft's original Dynamics. It sounds about the same as Dynamics as it opens; with a low limit or a lot of make-up it is up to about 4 dB louder, as its limit clips the peaks instead of limiting them.",
        "Dynamics Classic is AudioCraft's original version: about the same as it opens, up to about 4 dB louder with a low limit or a lot of make-up."),
    pair("Dynamics Processing", "Dynamics Processing Classic",
        "AudioCraft's original Dynamics Processing. It sounds about the same as Dynamics Processing as it opens; once the settings are changed it is louder: a few dB with a low limit or a lot of make-up (its limit clips instead of limiting), and much more with a high Expander Below (its expander is gentler).",
        "Dynamics Processing Classic is AudioCraft's original version: about the same as it opens, louder once the limit, the make-up or the expander is turned up."),
    pair("Hard Limiter", "Hard Limiter Classic",
        "AudioCraft's original limiter. It does not look ahead, so it adds no delay, but it holds loud peaks down at once and can sound harsher.",
        "Hard Limiter Classic is AudioCraft's original version: no delay, but harsher on loud peaks."),
    pair("Multiband Compressor", "Multiband Compressor Classic",
        "AudioCraft's original three-band compressor. It sounds about 3 dB quieter than Multiband Compressor.",
        "Multiband Compressor Classic is AudioCraft's original version, a little quieter."),
    pair("Single-band Compressor", "Single-band Compressor Classic",
        "AudioCraft's original compressor. It sounds about the same as Single-band Compressor as it opens; once the settings are changed it can differ by a few dB, mostly louder with a slow attack or a low threshold.",
        "Single-band Compressor Classic is AudioCraft's original version: about the same as it opens, a few dB different (mostly louder) once the settings are changed."),
    pair("Tube-modeled Compressor", "Tube-modeled Compressor Classic",
        "AudioCraft's original tube compressor. Has a Drive setting for tube warmth; sounds about 5 dB louder than Tube-modeled Compressor.",
        "Tube-modeled Compressor Classic is AudioCraft's original version, with a Drive setting."),
    pair("Analog Delay", "Analog Delay Classic",
        "AudioCraft's original analog delay. Its Tone moves smoothly instead of in three steps, and it sounds about 6 dB louder than Analog Delay.",
        "Analog Delay Classic is AudioCraft's original version, with a smooth Tone control and a louder sound."),
    pair("Delay", "Delay Classic",
        "AudioCraft's original delay. The dry sound stays at full level as Mix goes up, so it sounds about 3 dB louder than Delay.",
        "Delay Classic is AudioCraft's original version: the dry sound stays at full level as Mix goes up."),
    pair("FFT Filter", "FFT Filter Classic",
        "AudioCraft's original FFT filter. It follows the curve with a shorter filter, so it delays the sound less.",
        "FFT Filter Classic is AudioCraft's original version, which delays the sound less."),
    pair("Graphic Equalizer", "Graphic Equalizer Classic",
        "AudioCraft's original graphic equalizer. Its bands are shaped differently, so neighbouring sliders add up differently than in Graphic Equalizer.",
        "Graphic Equalizer Classic is AudioCraft's original version, with differently shaped bands."),
    pair("Parametric Equalizer", "Parametric Equalizer Classic",
        "AudioCraft's original parametric equalizer. Its high-pass and low-pass follow their Q setting.",
        "Parametric Equalizer Classic is AudioCraft's original version, whose high-pass and low-pass follow their Q."),
    pair("Chorus", "Chorus Classic",
        "AudioCraft's original chorus: one voice instead of three, about 4 dB louder than Chorus.",
        "Chorus Classic is AudioCraft's original version: one voice, a little louder."),
    pair("Chorus/Flanger", "Chorus/Flanger Classic",
        "AudioCraft's original Chorus/Flanger. It sounds about 4 dB louder than Chorus/Flanger.",
        "Chorus/Flanger Classic is AudioCraft's original version, a little louder."),
    pair("Flanger", "Flanger Classic",
        "AudioCraft's original flanger, with narrower stereo movement than Flanger.",
        "Flanger Classic is AudioCraft's original version, with narrower stereo movement."),
    pair("Phaser", "Phaser Classic",
        "AudioCraft's original phaser. It sounds slightly louder than Phaser.",
        "Phaser Classic is AudioCraft's original version, slightly louder."),
    pair("Adaptive Noise Reduction", "Adaptive Noise Reduction Classic",
        "AudioCraft's original noise reduction. It takes away more noise than Adaptive Noise Reduction and has a Noise Reduction amount.",
        "Adaptive Noise Reduction Classic is AudioCraft's original version: it takes away more and has an amount setting."),
    pair("Automatic Click Remover", "Automatic Click Remover Classic",
        "AudioCraft's original click remover, with its own way of finding and mending clicks. It delays the sound less.",
        "Automatic Click Remover Classic is AudioCraft's original version, with a different method."),
    pair("DeNoise", "DeNoise Classic",
        "AudioCraft's original DeNoise. It takes away more noise than DeNoise.",
        "DeNoise Classic is AudioCraft's original version, which takes away more."),
    pair("DeReverb", "DeReverb Classic",
        "AudioCraft's original DeReverb, with a Reduce By setting and its own method.",
        "DeReverb Classic is AudioCraft's original version, with a Reduce By setting."),
    pair("Hiss Reduction", "Hiss Reduction Classic",
        "AudioCraft's original hiss reduction. It works only above its Above frequency, so the lower sound is left alone.",
        "Hiss Reduction Classic is AudioCraft's original version, with an Above frequency."),
    pair("Convolution Reverb", "Convolution Reverb Classic",
        "AudioCraft's original convolution reverb, with its own five rooms (the cathedral rings for 6 seconds). It delays the sound more, which playback makes up for.",
        "Convolution Reverb Classic is AudioCraft's original version, with its own five rooms."),
    pair("Full Reverb", "Full Reverb Classic",
        "AudioCraft's original full reverb. It sounds about 2 dB louder than Full Reverb.",
        "Full Reverb Classic is AudioCraft's original version, a little louder."),
    pair("Reverb", "Reverb Classic",
        "AudioCraft's original reverb. Has a Width setting; sounds a little louder than Reverb.",
        "Reverb Classic is AudioCraft's original version, with a Width setting."),
    pair("Studio Reverb", "Studio Reverb Classic",
        "AudioCraft's original studio reverb, with a different room sound than Studio Reverb.",
        "Studio Reverb Classic is AudioCraft's original version, with a different room sound."),
    pair("Surround Reverb", "Surround Reverb Classic",
        "AudioCraft's original surround reverb, with a different room sound than Surround Reverb.",
        "Surround Reverb Classic is AudioCraft's original version, with a different room sound."),
    pair("Guitar Suite", "Guitar Suite Classic",
        "AudioCraft's original guitar suite. Has a Tone setting and its own amp sound, about 8 dB louder than Guitar Suite.",
        "Guitar Suite Classic is AudioCraft's original version, with a Tone setting."),
    pair("Mastering", "Mastering Classic",
        "AudioCraft's original mastering chain. It sounds about 2 dB louder than Mastering.",
        "Mastering Classic is AudioCraft's original version, a little louder."),
    pair("Vocal Enhancer", "Vocal Enhancer Classic",
        "AudioCraft's original vocal enhancer. It sounds about 5 dB louder than Vocal Enhancer.",
        "Vocal Enhancer Classic is AudioCraft's original version, louder."),
];

/// The menu entry, button and undo step that turn craft's effect into its Classic.
pub const SWITCH: &str = "Use the Classic Version";

/// The Classic versions' commands: each opens its effect (`command_effect`), and the switch of a rack's
/// effect to its Classic. The ids keep 1.6.0's form ("effect.reverb_extra", saved shortcuts name them;
/// the three added in 1.7.0 follow it). Checked against `EXTRAS` by
/// `every_extra_has_its_command`.
pub const COMMANDS: &[crate::commands::Cmd] = &[
    crate::commands::Cmd { id: "effect.dynamics_extra", title: "Dynamics Classic", shortcut: "", doc: "AudioCraft's original Dynamics. It sounds about the same as Dynamics as it opens; with a low limit or a lot of make-up it is up to about 4 dB louder, as its limit clips the peaks instead of limiting them." },
    crate::commands::Cmd { id: "effect.dynamics_processing_extra", title: "Dynamics Processing Classic", shortcut: "", doc: "AudioCraft's original Dynamics Processing. It sounds about the same as Dynamics Processing as it opens; once the settings are changed it is louder: a few dB with a low limit or a lot of make-up (its limit clips instead of limiting), and much more with a high Expander Below (its expander is gentler)." },
    crate::commands::Cmd { id: "effect.hard_limiter_extra", title: "Hard Limiter Classic", shortcut: "", doc: "AudioCraft's original limiter. It does not look ahead, so it adds no delay, but it holds loud peaks down at once and can sound harsher." },
    crate::commands::Cmd { id: "effect.multiband_compressor_extra", title: "Multiband Compressor Classic", shortcut: "", doc: "AudioCraft's original three-band compressor. It sounds about 3 dB quieter than Multiband Compressor." },
    crate::commands::Cmd { id: "effect.single_band_compressor_extra", title: "Single-band Compressor Classic", shortcut: "", doc: "AudioCraft's original compressor. It sounds about the same as Single-band Compressor as it opens; once the settings are changed it can differ by a few dB, mostly louder with a slow attack or a low threshold." },
    crate::commands::Cmd { id: "effect.tube_modeled_compressor_extra", title: "Tube-modeled Compressor Classic", shortcut: "", doc: "AudioCraft's original tube compressor. Has a Drive setting for tube warmth; sounds about 5 dB louder than Tube-modeled Compressor." },
    crate::commands::Cmd { id: "effect.analog_delay_extra", title: "Analog Delay Classic", shortcut: "", doc: "AudioCraft's original analog delay. Its Tone moves smoothly instead of in three steps, and it sounds about 6 dB louder than Analog Delay." },
    crate::commands::Cmd { id: "effect.delay_extra", title: "Delay Classic", shortcut: "", doc: "AudioCraft's original delay. The dry sound stays at full level as Mix goes up, so it sounds about 3 dB louder than Delay." },
    crate::commands::Cmd { id: "effect.fft_filter_extra", title: "FFT Filter Classic", shortcut: "", doc: "AudioCraft's original FFT filter. It follows the curve with a shorter filter, so it delays the sound less." },
    crate::commands::Cmd { id: "effect.graphic_equalizer_extra", title: "Graphic Equalizer Classic", shortcut: "", doc: "AudioCraft's original graphic equalizer. Its bands are shaped differently, so neighbouring sliders add up differently than in Graphic Equalizer." },
    crate::commands::Cmd { id: "effect.parametric_equalizer_extra", title: "Parametric Equalizer Classic", shortcut: "", doc: "AudioCraft's original parametric equalizer. Its high-pass and low-pass follow their Q setting." },
    crate::commands::Cmd { id: "effect.chorus_extra", title: "Chorus Classic", shortcut: "", doc: "AudioCraft's original chorus: one voice instead of three, about 4 dB louder than Chorus." },
    crate::commands::Cmd { id: "effect.chorus_flanger_extra", title: "Chorus/Flanger Classic", shortcut: "", doc: "AudioCraft's original Chorus/Flanger. It sounds about 4 dB louder than Chorus/Flanger." },
    crate::commands::Cmd { id: "effect.flanger_extra", title: "Flanger Classic", shortcut: "", doc: "AudioCraft's original flanger, with narrower stereo movement than Flanger." },
    crate::commands::Cmd { id: "effect.phaser_extra", title: "Phaser Classic", shortcut: "", doc: "AudioCraft's original phaser. It sounds slightly louder than Phaser." },
    crate::commands::Cmd { id: "effect.adaptive_noise_reduction_extra", title: "Adaptive Noise Reduction Classic", shortcut: "", doc: "AudioCraft's original noise reduction. It takes away more noise than Adaptive Noise Reduction and has a Noise Reduction amount." },
    crate::commands::Cmd { id: "effect.automatic_click_remover_extra", title: "Automatic Click Remover Classic", shortcut: "", doc: "AudioCraft's original click remover, with its own way of finding and mending clicks. It delays the sound less." },
    crate::commands::Cmd { id: "effect.denoise_extra", title: "DeNoise Classic", shortcut: "", doc: "AudioCraft's original DeNoise. It takes away more noise than DeNoise." },
    crate::commands::Cmd { id: "effect.dereverb_extra", title: "DeReverb Classic", shortcut: "", doc: "AudioCraft's original DeReverb, with a Reduce By setting and its own method." },
    crate::commands::Cmd { id: "effect.hiss_reduction_extra", title: "Hiss Reduction Classic", shortcut: "", doc: "AudioCraft's original hiss reduction. It works only above its Above frequency, so the lower sound is left alone." },
    crate::commands::Cmd { id: "effect.convolution_reverb_extra", title: "Convolution Reverb Classic", shortcut: "", doc: "AudioCraft's original convolution reverb, with its own five rooms (the cathedral rings for 6 seconds). It delays the sound more, which playback makes up for." },
    crate::commands::Cmd { id: "effect.full_reverb_extra", title: "Full Reverb Classic", shortcut: "", doc: "AudioCraft's original full reverb. It sounds about 2 dB louder than Full Reverb." },
    crate::commands::Cmd { id: "effect.reverb_extra", title: "Reverb Classic", shortcut: "", doc: "AudioCraft's original reverb. Has a Width setting; sounds a little louder than Reverb." },
    crate::commands::Cmd { id: "effect.studio_reverb_extra", title: "Studio Reverb Classic", shortcut: "", doc: "AudioCraft's original studio reverb, with a different room sound than Studio Reverb." },
    crate::commands::Cmd { id: "effect.surround_reverb_extra", title: "Surround Reverb Classic", shortcut: "", doc: "AudioCraft's original surround reverb, with a different room sound than Surround Reverb." },
    crate::commands::Cmd { id: "effect.guitar_suite_extra", title: "Guitar Suite Classic", shortcut: "", doc: "AudioCraft's original guitar suite. Has a Tone setting and its own amp sound, about 8 dB louder than Guitar Suite." },
    crate::commands::Cmd { id: "effect.mastering_extra", title: "Mastering Classic", shortcut: "", doc: "AudioCraft's original mastering chain. It sounds about 2 dB louder than Mastering." },
    crate::commands::Cmd { id: "effect.vocal_enhancer_extra", title: "Vocal Enhancer Classic", shortcut: "", doc: "AudioCraft's original vocal enhancer. It sounds about 5 dB louder than Vocal Enhancer." },
    crate::commands::Cmd {
        id: "rack.use_extra_version",
        title: SWITCH,
        shortcut: "",
        doc: "Replace the picked rack effect with its Classic (AudioCraft's original version), every setting and automation lane carried over. One undo step.",
    },
];

/// The pair craft's effect `name` belongs to.
pub fn for_base(name: &str) -> Option<&'static ExtraInfo> {
    EXTRAS.iter().find(|x| x.base == name)
}

/// The pair the Classic `name` belongs to.
pub fn for_extra(name: &str) -> Option<&'static ExtraInfo> {
    EXTRAS.iter().find(|x| x.extra == name)
}

/// A Classic's name for what 1.6.0 called it ("Reverb Extra", any letter case, and "Graphic
/// Equalizer Extra (10 Bands)"): scripts and the assistant may still say it. None for any other name.
pub fn current_name(name: &str) -> Option<String> {
    let (n, rest) = split_bands(name.trim());
    let base = n.get(..n.len().checked_sub(" extra".len())?).filter(|_| n.to_lowercase().ends_with(" extra"))?;
    EXTRAS.iter().find(|x| x.base.eq_ignore_ascii_case(base)).map(|x| format!("{}{rest}", x.extra))
}

/// A lane only plays while its stored effect name is its slot's effect's (`session::FxAuto`):
/// the lanes a 1.6.0 session saved for "Reverb Extra" are renamed to "Reverb Classic" on opening.
pub fn rename_old_lanes(tracks: &mut [crate::session::Track]) {
    for t in tracks.iter_mut() {
        for p in t.auto.params.iter_mut() {
            if let Some(now) = current_name(&p.fx_name) {
                rename_lane(p, &now);
            }
        }
    }
}

/// The lanes of rack slot `slot` of `t` follow its effect's new name `name` (craft's effect
/// turned into its Classic keeps them, with their label).
pub fn rename_slot_lanes(t: &mut crate::session::Track, slot: usize, name: &str) {
    let prefix = format!("fx.{slot}.");
    for p in t.auto.params.iter_mut().filter(|p| p.key.starts_with(&prefix)) {
        rename_lane(p, name);
    }
}

fn rename_lane(p: &mut crate::session::AutoParam, name: &str) {
    if let Some(rest) = p.label.strip_prefix(&format!("{}: ", p.fx_name)) {
        p.label = format!("{name}: {rest}");
    }
    p.fx_name = name.to_string();
}

/// The Classic a command of `COMMANDS` opens, at its defaults.
pub fn command_effect(id: &str) -> Option<Effect> {
    let c = COMMANDS.iter().find(|c| c.id == id && c.id.starts_with("effect."))?;
    Effect::all_defaults().into_iter().find(|e| e.name() == c.title)
}

/// Whether `e` is one of craft's effects that has an Extra.
pub fn has_extra(e: &Effect) -> bool {
    !matches!(e, Effect::Extra(_) | Effect::Plugin { .. } | Effect::Imported { .. }) && for_base(e.name()).is_some()
}

/// The Extra's name for the counterpart `inner` (None: `inner` has no Extra).
pub fn extra_name(inner: &Effect) -> Option<&'static str> {
    if matches!(inner, Effect::Extra(_) | Effect::Plugin { .. } | Effect::Imported { .. }) {
        return None;
    }
    for_base(inner.name()).map(|x| x.extra)
}

/// A setting only the Extra uses: the Reverb's Width, the Tube-modeled Compressor's Drive, the
/// Guitar Suite's Tone, the Hiss Reduction's Above (stored as `Option`, kept by craft's effect
/// unused), and two settings every version stores that craft's effect leaves alone (the Adaptive
/// Noise Reduction's amount, the DeReverb's Reduce By).
pub struct OldOnly {
    pub base: &'static str,
    /// The setting's automation path.
    pub path: &'static str,
    pub label: &'static str,
    pub unit: &'static str,
    /// Its 1.4.0 default.
    pub default: f32,
}

pub const OLD_ONLY: &[OldOnly] = &[
    OldOnly { base: "Reverb", path: "width", label: "Width", unit: "", default: 1.0 },
    OldOnly { base: "Tube-modeled Compressor", path: "drive", label: "Drive", unit: "", default: 0.4 },
    OldOnly { base: "Guitar Suite", path: "tone_hz", label: "Tone", unit: " Hz", default: 3500.0 },
    OldOnly { base: "Hiss Reduction", path: "cutoff_hz", label: "Above", unit: " Hz", default: 4000.0 },
    OldOnly { base: "Adaptive Noise Reduction", path: "amount", label: "Noise Reduction", unit: "", default: 0.8 },
    OldOnly { base: "DeReverb", path: "reduce_db", label: "Reduce By", unit: " dB", default: 12.0 },
];

/// The 1.4.0 default of the Spectral Repair's Above frequency for `mode` (only the Hiss
/// Reduction uses it; the others stored 0).
fn cutoff_default(mode: u8) -> f32 {
    if mode == 2 { 4000.0 } else { 0.0 }
}

/// The automation paths `e` (a counterpart) stores only for its Extra, whatever its mode: craft's
/// effect leaves them out of its automatable settings.
pub fn hidden_paths(e: &Effect) -> &'static [&'static str] {
    match e {
        Effect::Reverb { .. } => &["width"],
        Effect::TubeCompressor { .. } => &["drive"],
        Effect::GuitarSuite { .. } => &["tone_hz"],
        Effect::SpectralRepair { .. } => &["cutoff_hz"],
        _ => &[],
    }
}

/// Give the Extra-only settings `e` does not hold their 1.4.0 defaults (an Extra's settings are
/// then all there: its editor, automation and scripts see them).
pub fn fill_defaults(e: &mut Effect) {
    let name = e.name().to_string();
    let default = |path: &str| OLD_ONLY.iter().find(|o| o.base == name && o.path == path).map_or(0.0, |o| o.default);
    match e {
        Effect::Reverb { width, .. } => {
            width.get_or_insert(default("width"));
        }
        Effect::TubeCompressor { drive, .. } => {
            drive.get_or_insert(default("drive"));
        }
        Effect::GuitarSuite { tone_hz, .. } => {
            tone_hz.get_or_insert(default("tone_hz"));
        }
        Effect::SpectralRepair { mode, cutoff_hz, .. } => {
            // only the Hiss Reduction has an Above; the others stored 0
            cutoff_hz.get_or_insert(if *mode == 2 { default("cutoff_hz") } else { cutoff_default(*mode) });
        }
        _ => {}
    }
}

/// The Extra of craft's effect `e`, every setting carried over (the Extra-only ones the session
/// holds, the rest at their 1.4.0 defaults). None when `e` has no Extra.
pub fn to_extra(e: &Effect) -> Option<Effect> {
    if !has_extra(e) {
        return None;
    }
    let mut inner = e.clone();
    fill_defaults(&mut inner);
    Some(Effect::Extra(Box::new(inner)))
}

/// The Extra-only values craft's effect `e` holds from an older session (label, value, unit):
/// the stored Width, Drive, Tone and Above, and an amount or Reduce By off its default.
pub fn loaded_old_values(e: &Effect) -> Vec<(&'static str, f32, &'static str)> {
    let v = match e {
        Effect::Reverb { width: Some(w), .. } => Some((0, *w)),
        Effect::TubeCompressor { drive: Some(d), .. } => Some((1, *d)),
        Effect::GuitarSuite { tone_hz: Some(t), .. } => Some((2, *t)),
        Effect::SpectralRepair { mode: 2, cutoff_hz: Some(c), .. } => Some((3, *c)),
        Effect::SpectralRepair { mode: 0, amount, .. } if (*amount - 0.8).abs() > 1e-6 => Some((4, *amount)),
        Effect::SpectralRepair { mode: 3, reduce_db, .. } if (*reduce_db - 12.0).abs() > 1e-6 => Some((5, *reduce_db)),
        _ => None,
    };
    v.filter(|(_, x)| x.is_finite()).map(|(i, x)| (OLD_ONLY[i].label, x, OLD_ONLY[i].unit)).into_iter().collect()
}

/// A value as a note writes it: whole numbers plain, others with up to two decimals.
fn show(v: f32) -> String {
    if (v - v.round()).abs() < 0.005 {
        format!("{:.0}", v)
    } else {
        format!("{:.2}", v).trim_end_matches('0').to_string()
    }
}

/// The note `e` shows in its dialog and rack window: an Extra's, or craft's effect's (with the
/// Extra-only values an older session left with it). None for an effect without a pair.
pub fn note(e: &Effect) -> Option<String> {
    if let Effect::Extra(inner) = e {
        return extra_name(inner).and_then(for_extra).map(|x| x.note.to_string());
    }
    if !has_extra(e) {
        return None;
    }
    let x = for_base(e.name())?;
    let mut s = x.base_note.to_string();
    for (label, v, unit) in loaded_old_values(e) {
        let article = if label.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" };
        s.push_str(&format!(" This session has {article} {label} of {}{unit} for the Classic version.", show(v)));
    }
    Some(s)
}

/// The note a menu entry shows as its tooltip (`label`: an effect's menu entry, either version,
/// "Graphic Equalizer (10 Bands)" too).
pub fn menu_note(label: &str) -> Option<&'static str> {
    let name = split_bands(label).0;
    for_extra(name).map(|x| x.note).or_else(|| for_base(name).map(|x| x.base_note))
}

/// A menu entry's effect name and what follows it (" (10 Bands)").
fn split_bands(label: &str) -> (&str, &str) {
    match label.find(" (") {
        Some(i) => (&label[..i], &label[i..]),
        None => (label, ""),
    }
}

/// The entry of the Classic the menus put under craft's entry `label`: "Reverb Classic",
/// "Graphic Equalizer Classic (10 Bands)".
pub fn menu_extra(label: &str) -> Option<String> {
    let (name, rest) = split_bands(label);
    for_base(name).map(|x| format!("{}{rest}", x.extra))
}

/// Craft's entry an Extra's menu entry stands under (`menu_extra` backwards).
pub fn menu_base(label: &str) -> Option<String> {
    let (name, rest) = split_bands(label);
    for_extra(name).map(|x| format!("{}{rest}", x.base))
}

/// A processor for the Extra of `inner` (its 1.4.0 code). An Extra of an effect that has none (a
/// hand-edited session) plays as that effect.
pub fn make(inner: &Effect, rate: f32) -> Box<dyn Processor> {
    match build(&safe_settings(inner), rate) {
        Some(p) => Box::new(ExtraProc(p)),
        None => inner.make(rate),
    }
}

/// `inner` with what no knob gives made safe: a value that is not a number takes the effect's
/// default, then every value its safe range (`Effect::sanitized`, which sessions, presets and the
/// clipboard already go through, but which cannot see a NaN). The 1.4.0 code relied on that;
/// settings a knob, a session or the assistant gives come out unchanged.
fn safe_settings(inner: &Effect) -> Effect {
    let mut e = inner.clone();
    let fix = |x: &mut f32, d: f32| {
        if !x.is_finite() {
            *x = d;
        }
    };
    // the lists, whatever their length
    match &mut e {
        Effect::GraphicEq { gains, .. } => gains.iter_mut().for_each(|g| {
            fix(g, 0.0);
            *g = g.clamp(-150.0, 150.0);
        }),
        Effect::FftFilter { points } => points.retain(|p| p.0.is_finite() && p.1.is_finite()),
        Effect::ParametricEq { bands, .. } => {
            for b in bands.iter_mut() {
                fix(&mut b.freq, 1000.0);
                fix(&mut b.gain_db, 0.0);
                fix(&mut b.q, 0.707);
            }
        }
        _ => {}
    }
    if let Some(mut d) = crate::rack::default_of(inner) {
        fill_defaults(&mut d);
        for (path, _, v, ..) in Effect::Extra(Box::new(d)).auto_params() {
            if let Some(x) = e.num_mut(&path) {
                fix(x, v);
                // the settings whose names `safe_value` does not know, within limits far past
                // their knobs (only a value no knob, session or script gives is moved)
                if let Some((lo, hi)) = limits(path.rsplit('.').next().unwrap_or(&path)) {
                    *x = x.clamp(lo, hi);
                }
            }
        }
    }
    e.sanitized()
}

/// Wide limits for the 1.4.0 settings `safe_value` has no range for (`safe_settings`).
fn limits(leaf: &str) -> Option<(f32, f32)> {
    Some(match leaf {
        "drive" | "comp" | "exciter" | "depth" | "early" | "center" | "sensitivity" | "amount" | "dry" | "wet" => (0.0, 10.0),
        "threshold" | "thr_low" | "thr_mid" | "thr_high" | "input_boost" => (-150.0, 150.0),
        "x1" | "x2" => (1.0, 100_000.0),
        "rate" => (0.0, 1000.0),
        _ => return None,
    })
}

/// The 1.4.0 processor of craft's effect `e`, for settings craft's can't play
/// (`fxcraft::kept_original`). None for an effect without an Extra.
pub fn original(e: &Effect, rate: f32) -> Option<Box<dyn Processor>> {
    build(&safe_settings(e), rate)
}

/// 1.4.0's `Effect::make` for the effects with an Extra (its settings as they were stored).
fn build(inner: &Effect, rate: f32) -> Option<Box<dyn Processor>> {
    extra_name(inner)?;
    Some(match inner.clone() {
        Effect::ParametricEq { bands, master_db } => Box::new(FilterChain {
            filters: band_filters(&bands, rate),
            state: vec![],
            gain: undb(master_db),
        }),
        Effect::Compressor { threshold, ratio, attack_ms, release_ms, makeup } => Box::new(Dynamics {
            mode: DynMode::Compress { threshold, ratio },
            att: coef(attack_ms, rate),
            rel: coef(release_ms, rate),
            env: 0.0,
            gain: 1.0,
            makeup: undb(makeup),
        }),
        Effect::DynamicsProcessing { gate_db, comp_db, ratio, ceiling_db, makeup } => {
            Box::new(DynamicsProc::new(rate, gate_db, comp_db, ratio, ceiling_db, makeup))
        }
        Effect::Dynamics { gate_db, comp_db, ratio, limit_db, makeup } => {
            Box::new(DynamicsProc::new(rate, gate_db, comp_db, ratio, limit_db, makeup))
        }
        Effect::HardLimiter { ceiling_db, input_boost, release_ms } => Box::new(Limiter {
            ceiling: undb(ceiling_db),
            boost: undb(input_boost),
            rel: coef(release_ms, rate),
            gain: 1.0,
        }),
        Effect::Delay { time_ms, feedback, mix } => Box::new(DelayFx {
            len: ((time_ms / 1000.0) * rate).max(1.0) as usize,
            room: crate::dsp::line_room(rate, 5.0) + 2,
            fb: feedback,
            mix,
            k: crate::dsp::glide_coef(rate),
            lines: vec![],
        }),
        Effect::Reverb { room, damping, width, mix } => Box::new(Freeverb::new(rate, room, damping, width.unwrap_or(1.0), mix)),
        Effect::Chorus { rate: r, depth_ms, mix } => Box::new(ModDelay::new(rate, r, 15.0, depth_ms, 0.0, mix)),
        Effect::Flanger { rate: r, depth_ms, feedback, mix } => Box::new(ModDelay::new(rate, r, 0.5, depth_ms, feedback, mix)),
        Effect::Phaser { stages, rate: r, depth, feedback, mix } => Box::new(Phaser::new(rate, stages, r, depth, feedback, mix)),
        Effect::ChorusFlanger { flanger, rate: r, depth_ms, feedback, mix } => {
            if flanger {
                Box::new(ModDelay::new(rate, r, 0.5, depth_ms.min(10.0), feedback, mix))
            } else {
                Box::new(ModDelay::new(rate, r, 15.0, depth_ms, feedback * 0.5, mix))
            }
        }
        Effect::AnalogDelay { time_ms, feedback, drive, spread_ms, tone_hz, mix } => {
            Box::new(crate::fx2::AnalogDelay::new(rate, time_ms, feedback, drive, spread_ms, mix, tone_hz))
        }
        Effect::Multiband { x1, x2, thr_low, thr_mid, thr_high, ratio, makeup } => {
            Box::new(Multiband::new(rate, x1, x2, [thr_low, thr_mid, thr_high], [ratio; 3], makeup))
        }
        Effect::TubeCompressor { threshold, ratio, attack_ms, release_ms, drive, makeup } => {
            Box::new(TubeComp::new(rate, threshold, ratio, attack_ms, release_ms, drive.unwrap_or(0.4), makeup))
        }
        Effect::GraphicEq { gains, master_db } => Box::new(graphic_bank(rate, &gains, master_db)),
        Effect::FftFilter { points } => Box::new(Fir::design(rate, &points, 1023)),
        Effect::StudioReverb { decay, predelay_ms, damping, width, early, dry, wet, .. } => {
            Box::new(StudioReverb::new(rate, decay, predelay_ms, damping, width, early, dry, wet))
        }
        Effect::SurroundReverb { decay, predelay_ms, damping, center, dry, wet } => {
            Box::new(StudioReverb::new(rate, decay, predelay_ms, damping, 1.0 - center * 0.5, 0.5, dry, wet))
        }
        Effect::ConvolutionReverb { kind, mix } => Box::new(Convolver::preset(rate, kind, mix)),
        Effect::GuitarSuite { comp, drive, tone_hz, cab_hz, mix } => {
            let tone_hz = tone_hz.unwrap_or(3500.0);
            let mut chain: Vec<Box<dyn Processor>> = vec![];
            // the compressor is always in the chain (at 0 its threshold is out of reach, so
            // it passes the sound as it is): left out at 0, automating Compression down to 0
            // changed the chain and restarted the effect (ISSUES #528)
            chain.push(Box::new(TubeComp::new(
                rate,
                if comp > 0.0 { -10.0 - comp * 25.0 } else { f32::INFINITY },
                1.5 + comp.max(0.0) * 6.0,
                5.0,
                100.0,
                0.0,
                comp.max(0.0) * 8.0,
            )));
            chain.push(Box::new(Drive { k: 1.0 + drive * 30.0 }));
            chain.push(Box::new(Bank::new(
                vec![
                    Biquad::new(FilterKind::Peak, rate, fit(tone_hz, 200.0, rate * 0.4), 0.8, 4.0),
                    Biquad::new(FilterKind::HighPass, rate, 90.0, 0.707, 0.0),
                    Biquad::new(FilterKind::LowPass, rate, fit(cab_hz, 1000.0, rate * 0.45), 0.9, 0.0),
                ],
                -drive * 9.0,
            )));
            // Mix blends the dry guitar with the suite (it was thrown away: ISSUES.md #414)
            Box::new(DryWet::new(Box::new(Series(chain)), mix))
        }
        Effect::Mastering { low_db, mid_db, high_db, exciter, width, maximize_db } => Box::new(Series(vec![
            Box::new(Bank::new(
                vec![
                    Biquad::new(FilterKind::LowShelf, rate, 120.0, 0.707, low_db),
                    Biquad::new(FilterKind::Peak, rate, 1500.0, 0.8, mid_db),
                    Biquad::new(FilterKind::HighShelf, rate, 8000.0_f32.min(rate * 0.4), 0.707, high_db),
                ],
                0.0,
            )),
            Box::new(Exciter::new(rate, exciter)),
            Box::new(Widen { w: width }),
            Box::new(Maximizer { gain: undb(maximize_db), ceiling: undb(-0.3) }),
        ])),
        Effect::VocalEnhancer { mode } => {
            // 0 male, 1 female, 2 music: clarity EQ plus de-essing
            let (lo, pres, air) = match mode {
                1 => (220.0, 3500.0, 3.0),
                2 => (150.0, 2500.0, 1.5),
                _ => (160.0, 2800.0, 2.0),
            };
            Box::new(Series(vec![
                Box::new(Bank::new(
                    vec![
                        Biquad::new(FilterKind::HighPass, rate, 70.0, 0.707, 0.0),
                        Biquad::new(FilterKind::Peak, rate, lo, 1.0, -2.0),
                        Biquad::new(FilterKind::Peak, rate, pres, 1.0, air),
                    ],
                    0.0,
                )),
                Box::new(DeEsser::new(rate, 6500.0, -28.0, 8.0)),
            ]))
        }
        Effect::SpectralRepair { mode, amount, reduce_db, cutoff_hz } => {
            let m = match mode {
                2 => SpecMode::Hiss,
                3 => SpecMode::DeReverb,
                _ => SpecMode::Adaptive,
            };
            Box::new(Spectral::new(rate, m, amount, reduce_db, cutoff_hz.unwrap_or(cutoff_default(mode))))
        }
        Effect::ClickRemover { sensitivity } => Box::new(ClickRemover::new(sensitivity)),
        _ => return None,
    })
}

/// The equalizers' response (dB at a frequency) as the Extra plays it, for their graphs.
pub fn response(inner: &Effect, rate: f32) -> Option<Box<dyn Fn(f32) -> f32>> {
    let (filters, gain_db) = match inner {
        Effect::ParametricEq { bands, master_db } => (band_filters(bands, rate), *master_db),
        Effect::GraphicEq { gains, master_db } => {
            let b = graphic_bank(rate, gains, *master_db);
            let (f, g) = b.parts();
            (f.to_vec(), g)
        }
        _ => return None,
    };
    Some(Box::new(move |f| crate::audio::db(filters.iter().map(|b| b.response(f, rate)).product()) + gain_db))
}

/// An Extra's processor: the 1.4.0 one, given the counterpart's settings (`Effect::Extra`'s
/// inside), which is what its `update` and `set_auto` know.
struct ExtraProc(Box<dyn Processor>);

impl Processor for ExtraProc {
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        self.0.process(buf);
    }
    fn latency(&self) -> usize {
        self.0.latency()
    }
    fn takes(&self, e: &Effect) -> bool {
        matches!(e, Effect::Extra(inner) if self.0.takes(inner))
    }
    fn update(&mut self, e: &Effect) -> bool {
        match e {
            Effect::Extra(inner) => self.0.update(inner),
            _ => false,
        }
    }
    fn set_auto(&mut self, e: &Effect, path: &str, v: f32) -> bool {
        match e {
            Effect::Extra(inner) => self.0.set_auto(inner, path, v),
            _ => false,
        }
    }
    fn prepare(&mut self, channels: usize) {
        self.0.prepare(channels);
    }
    fn retune_mut(&mut self, fresh: &mut dyn Processor) -> bool {
        match fresh.as_any_mut().downcast_mut::<ExtraProc>() {
            Some(f) => self.0.retune_mut(f.0.as_mut()),
            None => false,
        }
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        match fresh.as_any().downcast_ref::<ExtraProc>() {
            Some(f) => self.0.retune(f.0.as_ref()),
            None => false,
        }
    }
    fn adopt_state(&mut self, s: &[u8]) {
        self.0.adopt_state(s);
    }
    fn tail(&self) -> usize {
        self.0.tail()
    }
}

// ---------------------------------------------------------------- the 1.4.0 code
//
// From b4899030 (`src/dsp.rs`, `src/fx2.rs`), unchanged but for the shared helpers it now takes
// from `fx2` and the `Option` the Extra-only settings are stored in.


/// 1.4.0's DeHummer: a notch at the hum's frequency and at each harmonic. One past the top is a
/// 0 dB (neutral) filter, so a frequency that moves keeps the filter count (ISSUES #528); never
/// more than the panel offers, whatever a preset, the clipboard or a .sesx holds (ISSUES #754).
pub struct HumNotches {
    chain: FilterChain,
    rate: f32,
}

impl HumNotches {
    pub fn new(rate: f32, freq: f32, harmonics: u32, q: f32) -> HumNotches {
        let filters = Vec::with_capacity(crate::dsp::DEHUM_MAX_HARMONICS as usize);
        let mut h = HumNotches { chain: FilterChain { filters, state: vec![], gain: 1.0 }, rate };
        h.set(freq, harmonics, q);
        h.prepare(2);
        h
    }

    /// Other settings, the filters' memory kept (nothing is allocated).
    pub fn set(&mut self, freq: f32, harmonics: u32, q: f32) {
        let (freq, q) = (if freq.is_finite() { freq.max(1.0) } else { 50.0 }, if q.is_finite() { q.clamp(0.05, 1000.0) } else { 30.0 });
        let rate = self.rate;
        self.chain.filters.clear();
        self.chain.filters.extend((1..=crate::dsp::DEHUM_MAX_HARMONICS).map(|h| {
            let f = h as f32 * freq;
            let kind = if h <= harmonics.max(1) && f < rate * 0.45 { FilterKind::Notch } else { FilterKind::Peak };
            Biquad::new(kind, rate, f.min(rate * 0.45), q, 0.0)
        }));
    }

    /// Forget the sound in the filters.
    pub fn clear(&mut self) {
        self.chain.state.iter_mut().flatten().for_each(|z| *z = BqState::default());
    }
}

impl Processor for HumNotches {
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        self.chain.process(buf);
    }
    fn prepare(&mut self, channels: usize) {
        self.chain.prepare(channels);
    }
}

/// The Parametric EQ's filters for its bands that are on, at `rate` (what plays, and what its
/// window draws).
pub(crate) fn band_filters(bands: &[EqBand], rate: f32) -> Vec<Biquad> {
    bands.iter().filter(|b| b.on).map(|b| Biquad::new(b.kind, rate, b.freq, b.q, b.gain_db)).collect()
}

struct FilterChain {
    filters: Vec<Biquad>,
    state: Vec<Vec<BqState>>,
    gain: f32,
}

impl Processor for FilterChain {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<FilterChain>() else {
            return false;
        };
        if f.filters.len() != self.filters.len() {
            return false;
        }
        self.filters.clone_from(&f.filters);
        self.gain = f.gain;
        true
    }
    fn prepare(&mut self, channels: usize) {
        if self.state.len() < channels {
            self.state.resize(channels, vec![BqState::default(); self.filters.len()]);
        }
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        if self.state.len() < buf.len() {
            self.state
                .resize(buf.len(), vec![BqState::default(); self.filters.len()]);
        }
        for (ci, c) in buf.iter_mut().enumerate() {
            let st = &mut self.state[ci];
            for s in c.iter_mut() {
                let mut x = *s;
                for (f, z) in self.filters.iter().zip(st.iter_mut()) {
                    x = z.run(f, x);
                }
                *s = x * self.gain;
            }
        }
    }
}

struct Limiter {
    ceiling: f32,
    boost: f32,
    rel: f32,
    gain: f32,
}

impl Processor for Limiter {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Limiter>() else {
            return false;
        };
        self.ceiling = f.ceiling;
        self.boost = f.boost;
        self.rel = f.rel;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = buf.first().map(|c| c.len()).unwrap_or(0);
        for i in 0..n {
            let lvl = buf
                .iter()
                .map(|c| (c[i] * self.boost).abs())
                .fold(0.0f32, f32::max);
            let need = if lvl * self.gain > self.ceiling {
                self.ceiling / lvl.max(1e-9)
            } else {
                1.0
            };
            if need < self.gain {
                self.gain = need;
            } else {
                self.gain = need + self.rel * (self.gain - need);
            }
            for c in buf.iter_mut() {
                c[i] = (c[i] * self.boost * self.gain).clamp(-self.ceiling, self.ceiling);
            }
        }
    }
}

struct DelayFx {
    len: usize,
    /// How long the lines are (see `line_room`): the longest time, so a new time glides within
    /// them (ISSUES #801).
    room: usize,
    fb: f32,
    mix: f32,
    /// `glide_coef` at its rate.
    k: f32,
    lines: Vec<GlideLine>,
}

impl Processor for DelayFx {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<DelayFx>() else {
            return false;
        };
        self.fb = f.fb;
        self.mix = f.mix;
        // a new delay time glides there: what the line holds keeps playing, no jump (#801)
        self.len = f.len.max(1);
        for l in self.lines.iter_mut() {
            l.set(self.len);
        }
        true
    }
    fn prepare(&mut self, channels: usize) {
        while self.lines.len() < channels {
            self.lines.push(GlideLine::new(self.room, self.len));
        }
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        while self.lines.len() < buf.len() {
            self.lines.push(GlideLine::new(self.room, self.len));
        }
        let n = buf.first().map(|c| c.len()).unwrap_or(0);
        for i in 0..n {
            for (c, line) in buf.iter_mut().zip(self.lines.iter_mut()) {
                let d = line.read(self.k);
                let x = c[i];
                line.write(flush_denormal(x + d * self.fb));
                c[i] = x + d * self.mix;
            }
        }
    }
}

struct Comb {
    buf: Vec<f32>,
    idx: usize,
    store: f32,
}

impl Comb {
    fn run(&mut self, x: f32, fb: f32, damp: f32) -> f32 {
        let y = self.buf[self.idx];
        self.store = flush_denormal(y * (1.0 - damp) + self.store * damp);
        self.buf[self.idx] = flush_denormal(x + self.store * fb);
        self.idx = (self.idx + 1) % self.buf.len();
        y
    }
}

struct Allpass {
    buf: Vec<f32>,
    idx: usize,
}

impl Allpass {
    fn run(&mut self, x: f32) -> f32 {
        let b = self.buf[self.idx];
        let y = -x + b;
        self.buf[self.idx] = flush_denormal(x + b * 0.5);
        self.idx = (self.idx + 1) % self.buf.len();
        y
    }
}

pub(crate) struct Freeverb {
    combs: [Vec<Comb>; 2],
    alls: [Vec<Allpass>; 2],
    fb: f32,
    damp: f32,
    width: f32,
    mix: f32,
}

impl Freeverb {
    pub(crate) fn new(rate: f32, room: f32, damping: f32, width: f32, mix: f32) -> Self {
        let sc = rate / 44100.0;
        let ct = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
        let at = [556, 441, 341, 225];
        let mk = |spread: usize| {
            (
                ct.iter()
                    .map(|&t| Comb {
                        buf: vec![0.0; (((t + spread) as f32) * sc).max(1.0) as usize],
                        idx: 0,
                        store: 0.0,
                    })
                    .collect::<Vec<_>>(),
                at.iter()
                    .map(|&t| Allpass {
                        buf: vec![0.0; (((t + spread) as f32) * sc).max(1.0) as usize],
                        idx: 0,
                    })
                    .collect::<Vec<_>>(),
            )
        };
        let (c0, a0) = mk(0);
        let (c1, a1) = mk(23);
        Freeverb {
            combs: [c0, c1],
            alls: [a0, a1],
            fb: 0.7 + room * 0.28,
            damp: damping * 0.4,
            width,
            mix,
        }
    }
}

impl Processor for Freeverb {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Freeverb>() else {
            return false;
        };
        self.fb = f.fb;
        self.damp = f.damp;
        self.width = f.width;
        self.mix = f.mix;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = buf.first().map(|c| c.len()).unwrap_or(0);
        let nch = buf.len();
        let wet1 = self.mix * (self.width / 2.0 + 0.5);
        let wet2 = self.mix * ((1.0 - self.width) / 2.0);
        for i in 0..n {
            let input = buf.iter().map(|c| c[i]).sum::<f32>() * 0.015 / nch as f32 * 2.0;
            let mut outs = [0.0f32; 2];
            for (s, out) in outs.iter_mut().enumerate() {
                let mut acc = 0.0;
                for c in self.combs[s].iter_mut() {
                    acc += c.run(input, self.fb, self.damp);
                }
                for a in self.alls[s].iter_mut() {
                    acc = a.run(acc);
                }
                *out = acc;
            }
            if nch == 1 {
                buf[0][i] =
                    buf[0][i] * (1.0 - self.mix * 0.5) + (outs[0] + outs[1]) * 0.5 * self.mix;
            } else {
                for (ci, c) in buf.iter_mut().enumerate() {
                    let (a, b) = if ci % 2 == 0 {
                        (outs[0], outs[1])
                    } else {
                        (outs[1], outs[0])
                    };
                    c[i] = c[i] * (1.0 - self.mix * 0.5) + a * wet1 + b * wet2;
                }
            }
        }
    }
}

struct ModDelay {
    rate: f32,
    lfo_hz: f32,
    base: f32,
    depth: f32,
    /// The delay and the sweep's depth playing now: they glide to `base` and `depth` (moved,
    /// they jumped and clicked; ISSUES #801).
    base_now: f32,
    depth_now: f32,
    k: f32,
    fb: f32,
    mix: f32,
    phase: f32,
    /// A quarter second each, the longest sweep: the line keeps its length, so a new depth only
    /// moves where it is read.
    lines: Vec<Vec<f32>>,
    pos: usize,
}

impl ModDelay {
    /// The line's length: a quarter second (and the delay asked for, if longer).
    fn room(&self) -> usize {
        line_room(self.rate, 0.25).max((self.base + self.depth + 4.0) as usize + 1)
    }

    fn new(rate: f32, lfo_hz: f32, base_ms: f32, depth_ms: f32, fb: f32, mix: f32) -> Self {
        let (base, depth) = (base_ms / 1000.0 * rate, depth_ms / 1000.0 * rate);
        ModDelay {
            rate,
            lfo_hz,
            base,
            depth,
            base_now: base,
            depth_now: depth,
            k: glide_coef(rate),
            fb,
            mix,
            phase: 0.0,
            lines: vec![],
            pos: 0,
        }
    }
}

impl Processor for ModDelay {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<ModDelay>() else {
            return false;
        };
        if (f.rate - self.rate).abs() > 0.5 {
            return false;
        }
        self.lfo_hz = f.lfo_hz;
        // the delay and the depth glide to their new values (ISSUES #801)
        self.base = f.base;
        self.depth = f.depth;
        self.fb = f.fb;
        self.mix = f.mix;
        true
    }
    fn prepare(&mut self, channels: usize) {
        let room = self.room();
        while self.lines.len() < channels {
            self.lines.push(vec![0.0; room]);
        }
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        // a quarter second: chorus and flanger sweeps move within it (ISSUES.md #416, #801)
        let room = self.room();
        while self.lines.len() < buf.len() {
            self.lines.push(vec![0.0; room]);
        }
        let n = buf.first().map(|c| c.len()).unwrap_or(0);
        let inc = 2.0 * PI * self.lfo_hz / self.rate;
        // the lines' own length (made at the room of their day): the position wraps at it
        let len = self.lines.iter().map(|l| l.len()).min().unwrap_or(room).max(1);
        self.pos %= len;
        let most = (len as f32 - 2.0).max(1.0);
        for i in 0..n {
            glide(&mut self.base_now, self.base, self.k, 1.0);
            glide(&mut self.depth_now, self.depth, self.k, 1.0);
            for (ci, (c, line)) in buf.iter_mut().zip(self.lines.iter_mut()).enumerate() {
                let ph = self.phase + ci as f32 * PI * 0.5;
                let d = (self.base_now + self.depth_now * (0.5 + 0.5 * ph.sin())).min(most);
                let delayed = read_behind(line, self.pos, d);
                let x = c[i];
                // flushed, so a fading feedback tail never runs on in denormals (ISSUES #418)
                line[self.pos] = flush_denormal(x + delayed * self.fb);
                c[i] = x * (1.0 - self.mix * 0.5) + delayed * self.mix;
            }
            self.pos = (self.pos + 1) % len;
            self.phase = (self.phase + inc) % (2.0 * PI);
        }
    }
}


/// Swept all-pass phaser.
pub struct Phaser {
    rate: f32,
    lfo: f32,
    inc: f32,
    stages: usize,
    depth: f32,
    fb: f32,
    mix: f32,
    lo: f32,
    hi: f32,
    state: Vec<(Vec<f32>, f32)>,
}

impl Phaser {
    pub fn new(rate: f32, stages: u32, lfo_hz: f32, depth: f32, feedback: f32, mix: f32) -> Self {
        // the sweep stays below Nyquist: past it the all-pass coefficient leaves -1..1 and the
        // state blows up (a 6 kHz file went silent after the default Phaser, ISSUES #420)
        let top = 0.45 * rate.max(1.0);
        let hi = 4000.0f32.min(top);
        let lo = 200.0f32.min(hi * 0.5);
        Phaser {
            rate,
            lfo: 0.0,
            inc: 2.0 * PI * lfo_hz.max(0.01) / rate,
            stages: (stages.clamp(2, 12) as usize) & !1,
            depth: depth.clamp(0.0, 1.0),
            fb: feedback.clamp(-0.95, 0.95),
            mix: mix.clamp(0.0, 1.0),
            lo,
            hi,
            state: vec![],
        }
    }
}

impl Processor for Phaser {
    fn prepare(&mut self, channels: usize) {
        ensure(&mut self.state, channels, || (vec![0.0; 12], 0.0));
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Phaser>() else {
            return false;
        };
        if f.stages != self.stages {
            return false;
        }
        self.inc = f.inc;
        self.depth = f.depth;
        self.fb = f.fb;
        self.mix = f.mix;
        self.lo = f.lo;
        self.hi = f.hi;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        ensure(&mut self.state, buf.len(), || (vec![0.0; 12], 0.0));
        for i in 0..n {
            for (ci, c) in buf.iter_mut().enumerate() {
                let ph = self.lfo + ci as f32 * PI * 0.5;
                let sweep = 0.5 + 0.5 * ph.sin() * self.depth;
                let f = self.lo * (self.hi / self.lo).powf(sweep);
                let t = (PI * f / self.rate).tan();
                let a = (t - 1.0) / (t + 1.0);
                let (z, last) = &mut self.state[ci];
                let x = c[i];
                let mut y = x + *last * self.fb;
                // the all-pass states and the feedback flushed: a fading tail never runs on in
                // denormals (ISSUES #418)
                for s in z.iter_mut().take(self.stages) {
                    let out = a * y + *s;
                    *s = crate::dsp::flush_denormal(y - a * out);
                    y = out;
                }
                *last = crate::dsp::flush_denormal(y);
                c[i] = x * (1.0 - self.mix * 0.5) + y * self.mix * 0.5 * 2.0 * 0.5;
            }
            self.lfo = (self.lfo + self.inc) % (2.0 * PI);
        }
    }
}

fn env_follow(env: &mut f32, x: f32, att: f32, rel: f32) {
    let k = if x > *env { att } else { rel };
    *env = x + k * (*env - x);
}

/// De-esser: detects energy in the sibilance band and turns that band down.
pub struct DeEsser {
    det: Biquad,
    split_lo: Biquad,
    thr: f32,
    max_red: f32,
    att: f32,
    rel: f32,
    env: f32,
    st: Vec<(BqState, BqState)>,
}

impl DeEsser {
    pub fn new(rate: f32, freq: f32, threshold_db: f32, reduction_db: f32) -> Self {
        DeEsser {
            det: Biquad::new(
                FilterKind::BandPass,
                rate,
                crate::audio::fit(freq, 2000.0, rate * 0.45),
                1.2,
                0.0,
            ),
            split_lo: Biquad::new(
                FilterKind::LowPass,
                rate,
                crate::audio::fit(freq * 0.75, 1500.0, rate * 0.45),
                0.707,
                0.0,
            ),
            thr: undb(threshold_db),
            max_red: undb(-reduction_db.abs()),
            att: coef(1.0, rate),
            rel: coef(60.0, rate),
            env: 0.0,
            st: vec![],
        }
    }
}

impl Processor for DeEsser {
    fn prepare(&mut self, channels: usize) {
        ensure(&mut self.st, channels, || (BqState::default(), BqState::default()));
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<DeEsser>() else {
            return false;
        };
        self.det = f.det;
        self.split_lo = f.split_lo;
        self.thr = f.thr;
        self.max_red = f.max_red;
        self.att = f.att;
        self.rel = f.rel;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        ensure(&mut self.st, buf.len(), || (BqState::default(), BqState::default()));
        for i in 0..n {
            let mut lvl = 0.0f32;
            for (ci, c) in buf.iter().enumerate() {
                lvl = lvl.max(self.st[ci].0.run(&self.det, c[i]).abs());
            }
            env_follow(&mut self.env, lvl, self.att, self.rel);
            let g = if self.env > self.thr {
                (self.thr / self.env).max(self.max_red)
            } else {
                1.0
            };
            for (ci, c) in buf.iter_mut().enumerate() {
                let low = self.st[ci].1.run(&self.split_lo, c[i]);
                let high = c[i] - low;
                c[i] = low + high * g;
            }
        }
    }
}

/// Feed-forward compressor core shared by several effects (dB domain, peak detector).
#[derive(Clone)]
pub struct Comp {
    thr: f32,
    ratio: f32,
    att: f32,
    rel: f32,
    env: f32,
    gain: f32,
}

impl Comp {
    /// The settings of `o`, keeping this compressor's level and gain.
    fn take_settings(&mut self, o: &Comp) {
        self.thr = o.thr;
        self.ratio = o.ratio;
        self.att = o.att;
        self.rel = o.rel;
    }

    pub fn new(rate: f32, thr_db: f32, ratio: f32, att_ms: f32, rel_ms: f32) -> Self {
        Comp {
            thr: thr_db,
            ratio: ratio.max(1.0),
            att: coef(att_ms, rate),
            rel: coef(rel_ms, rate),
            env: 0.0,
            gain: 1.0,
        }
    }
    #[inline]
    pub fn gain_for(&mut self, level: f32) -> f32 {
        env_follow(&mut self.env, level, self.att, self.rel);
        let d = crate::audio::db(self.env);
        let target = if d > self.thr {
            undb((self.thr + (d - self.thr) / self.ratio) - d)
        } else {
            1.0
        };
        let k = if target < self.gain {
            self.att
        } else {
            self.rel
        };
        self.gain = target + k * (self.gain - target);
        self.gain
    }
}

/// Three-band compressor with 2nd-order crossovers (bands sum back flat when untouched).
pub struct Multiband {
    lp1: Biquad,
    lp2: Biquad,
    st: Vec<[BqState; 2]>,
    /// Each channel's three band values in the sample being worked on: one per channel, sized
    /// with `st` (a fixed 8 left channels 9 and up unprocessed, ISSUES #423).
    bands: Vec<[f32; 3]>,
    comps: [Comp; 3],
    makeup: f32,
}

impl Multiband {
    pub fn new(
        rate: f32,
        x1: f32,
        x2: f32,
        thr: [f32; 3],
        ratio: [f32; 3],
        makeup_db: f32,
    ) -> Self {
        let x1 = crate::audio::fit(x1, 40.0, rate * 0.4);
        let x2 = crate::audio::fit(x2, x1 * 1.5, rate * 0.45);
        Multiband {
            lp1: Biquad::new(FilterKind::LowPass, rate, x1, 0.707, 0.0),
            lp2: Biquad::new(FilterKind::LowPass, rate, x2, 0.707, 0.0),
            st: vec![],
            bands: vec![],
            comps: [
                Comp::new(rate, thr[0], ratio[0], 20.0, 200.0),
                Comp::new(rate, thr[1], ratio[1], 10.0, 150.0),
                Comp::new(rate, thr[2], ratio[2], 5.0, 100.0),
            ],
            makeup: undb(crate::audio::fit(makeup_db, -150.0, 150.0)),
        }
    }
}

impl Processor for Multiband {
    fn prepare(&mut self, channels: usize) {
        ensure(&mut self.st, channels, || [BqState::default(); 2]);
        ensure(&mut self.bands, channels, || [0.0; 3]);
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Multiband>() else {
            return false;
        };
        self.lp1 = f.lp1;
        self.lp2 = f.lp2;
        for (c, o) in self.comps.iter_mut().zip(f.comps.iter()) {
            c.take_settings(o);
        }
        self.makeup = f.makeup;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        ensure(&mut self.st, buf.len(), || [BqState::default(); 2]);
        ensure(&mut self.bands, buf.len(), || [0.0; 3]);
        let bands = &mut self.bands;
        for i in 0..n {
            let mut lv = [0.0f32; 3];
            for (ci, (ch, band)) in buf.iter().zip(bands.iter_mut()).enumerate() {
                let x = ch[i];
                let low = self.st[ci][0].run(&self.lp1, x);
                let lowmid = self.st[ci][1].run(&self.lp2, x);
                let b = [low, lowmid - low, x - lowmid];
                for (l, v) in lv.iter_mut().zip(b) {
                    *l = l.max(v.abs());
                }
                *band = b;
            }
            let g = [
                self.comps[0].gain_for(lv[0]),
                self.comps[1].gain_for(lv[1]),
                self.comps[2].gain_for(lv[2]),
            ];
            for (ch, b) in buf.iter_mut().zip(bands.iter()) {
                ch[i] = (b[0] * g[0] + b[1] * g[1] + b[2] * g[2]) * self.makeup;
            }
        }
    }
}

/// Compressor followed by gentle tube-style asymmetric saturation.
pub struct TubeComp {
    comp: Comp,
    drive: f32,
    makeup: f32,
}

impl TubeComp {
    pub fn new(
        rate: f32,
        thr: f32,
        ratio: f32,
        att: f32,
        rel: f32,
        drive: f32,
        makeup_db: f32,
    ) -> Self {
        TubeComp {
            comp: Comp::new(rate, thr, ratio, att, rel),
            drive: drive.clamp(0.0, 1.0),
            makeup: undb(crate::audio::fit(makeup_db, -150.0, 150.0)),
        }
    }
}

impl Processor for TubeComp {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<TubeComp>() else {
            return false;
        };
        self.comp.take_settings(&f.comp);
        self.drive = f.drive;
        self.makeup = f.makeup;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        let k = 1.0 + self.drive * 3.0;
        for i in 0..n {
            let lvl = buf.iter().map(|c| c[i].abs()).fold(0.0f32, f32::max);
            let g = self.comp.gain_for(lvl) * self.makeup;
            for c in buf.iter_mut() {
                let x = c[i] * g;
                let y = if self.drive > 0.0 {
                    let s = x * k;
                    // asymmetric soft clip: positive side slightly harder (even harmonics)
                    let t = if s >= 0.0 {
                        s.tanh()
                    } else {
                        (s * 0.9).tanh() / 0.9
                    };
                    t / k.tanh().max(1e-3) * (1.0 - self.drive * 0.2) + x * self.drive * 0.2
                } else {
                    x
                };
                c[i] = y;
            }
        }
    }
}

/// Bank of biquads applied in series (graphic EQ, notch filter, scientific filter).
pub struct Bank {
    f: Vec<Biquad>,
    st: Vec<Vec<BqState>>,
    gain: f32,
}

impl Bank {
    pub fn new(f: Vec<Biquad>, gain_db: f32) -> Self {
        Bank {
            f,
            st: vec![],
            gain: undb(gain_db),
        }
    }
    /// The filters (for drawing a response graph) and the output gain in dB.
    pub fn parts(&self) -> (&[Biquad], f32) {
        (&self.f, crate::audio::db(self.gain))
    }
}

impl Processor for Bank {
    fn prepare(&mut self, channels: usize) {
        let bands = self.f.len();
        ensure(&mut self.st, channels, || vec![BqState::default(); bands]);
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Bank>() else {
            return false;
        };
        if f.f.len() != self.f.len() {
            return false;
        }
        self.f.clone_from(&f.f);
        self.gain = f.gain;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let bands = self.f.len();
        ensure(&mut self.st, buf.len(), || vec![BqState::default(); bands]);
        for (ci, c) in buf.iter_mut().enumerate() {
            let st = &mut self.st[ci];
            for s in c.iter_mut() {
                let mut x = *s;
                for (f, z) in self.f.iter().zip(st.iter_mut()) {
                    x = z.run(f, x);
                }
                *s = x * self.gain;
            }
        }
    }
}

/// Graphic EQ centre frequencies for 10, 20 or 30 bands (octave, 1/2 and 1/3 octave).
pub fn graphic_freqs(bands: usize) -> Vec<f32> {
    let (n, step) = match bands {
        30 => (30, 1.0 / 3.0),
        20 => (20, 0.5),
        _ => (10, 1.0),
    };
    (0..n)
        .map(|i| 31.25 * 2f32.powf(i as f32 * step))
        .filter(|f| *f < 20_500.0)
        .collect()
}

pub fn graphic_bank(rate: f32, gains: &[f32], master_db: f32) -> Bank {
    let freqs = graphic_freqs(gains.len());
    let q = match gains.len() {
        30 => 4.3,
        20 => 2.9,
        _ => 1.4,
    };
    let f = freqs
        .iter()
        .zip(gains.iter())
        // every band kept, a flat one too (a 0 dB peak passes the sound): a band dropping out
        // when its lane crossed 0 dB changed the count and rebuilt the bank on the audio thread,
        // with a click (REVIEW item 249)
        .filter(|(fr, _)| **fr < rate * 0.45)
        .map(|(fr, g)| Biquad::new(FilterKind::Peak, rate, *fr, q, *g))
        .collect();
    Bank::new(f, master_db)
}

/// Linear-phase FIR filter designed from a drawn response (frequency-sampling method).
pub struct Fir {
    taps: Vec<f32>,
    /// The taps run as a partitioned convolution: a 1023-tap filter costs a few transforms a
    /// block instead of 1023 multiply-adds a sample.
    conv: Convolver,
}

impl Fir {
    /// `points`: (frequency Hz, gain dB), interpolated on a log-frequency axis.
    pub fn design(rate: f32, points: &[(f32, f32)], len: usize) -> Fir {
        let n = len.clamp(64, 4096) | 1;
        let half = n / 2;
        let gain_at = |f: f32| -> f32 {
            if points.is_empty() {
                return 1.0;
            }
            let mut p = points.to_vec();
            p.sort_by(|a, b| a.0.total_cmp(&b.0));
            if f <= p[0].0 {
                return undb(p[0].1);
            }
            for w in p.windows(2) {
                if f <= w[1].0 {
                    let t = ((f.max(1.0)).ln() - w[0].0.max(1.0).ln())
                        / (w[1].0.max(1.0).ln() - w[0].0.max(1.0).ln()).max(1e-6);
                    return undb(w[0].1 + (w[1].1 - w[0].1) * t.clamp(0.0, 1.0));
                }
            }
            undb(p[p.len() - 1].1)
        };
        let m = 512;
        let mags: Vec<f32> = (0..=m)
            .map(|k| gain_at(k as f32 / m as f32 * rate * 0.5))
            .collect();
        // the impulse of that zero-phase response: (mags[0] + 2·Σ mags[k]·cos(πkx/m) +
        // mags[m]·cos(πx)) / 2m, which is the inverse transform of the response mirrored to 2m
        // bins, read at x mod 2m (one transform instead of n × m cosines)
        let period = 2 * m;
        let mut spec: Vec<num_complex::Complex<f32>> = (0..period)
            .map(|k| num_complex::Complex::new(mags[if k <= m { k } else { period - k }], 0.0))
            .collect();
        crate::fft::inverse(period).process(&mut spec);
        let mut taps = vec![0.0f32; n];
        for (i, t) in taps.iter_mut().enumerate() {
            let x = i as i64 - half as i64;
            let acc = spec[x.rem_euclid(period as i64) as usize].re;
            let w = 0.42 - 0.5 * (2.0 * PI * i as f32 / (n - 1) as f32).cos()
                + 0.08 * (4.0 * PI * i as f32 / (n - 1) as f32).cos();
            *t = acc / period as f32 * w;
        }
        Fir::from_taps(taps)
    }

    /// A filter of these taps, run by the partitioned convolver.
    pub fn from_taps(taps: Vec<f32>) -> Fir {
        let conv = Convolver::with_block(vec![taps.clone()], FIR_BLOCK, 1.0);
        Fir { taps, conv }
    }
}

/// The FFT Filter's block: its added latency (about 11 ms at 48 kHz).
const FIR_BLOCK: usize = 512;

#[cfg(test)]
impl Fir {
    pub fn taps_for_test(&self) -> Vec<f32> {
        self.taps.clone()
    }
}

impl Processor for Fir {
    fn latency(&self) -> usize {
        // the convolver's block and the linear-phase taps' own delay, centred at half their
        // length (REVIEW item 241)
        self.conv.latency() + self.taps.len() / 2
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        // a redrawn curve swaps the filter and keeps what is playing through it
        let Some(f) = fresh.as_any().downcast_ref::<Fir>() else {
            return false;
        };
        if f.taps.len() != self.taps.len() || f.conv.ir.block != self.conv.ir.block {
            return false;
        }
        self.taps.clone_from(&f.taps);
        self.conv.ir = f.conv.ir.clone();
        true
    }
    fn retune_mut(&mut self, fresh: &mut dyn Processor) -> bool {
        // as `retune`, but the old kernel goes into the fresh processor, which is freed off the
        // audio thread: replaced here, its last reference was freed here (ISSUES #800)
        let Some(f) = fresh.as_any_mut().downcast_mut::<Fir>() else {
            return false;
        };
        if f.taps.len() != self.taps.len() || f.conv.ir.block != self.conv.ir.block {
            return false;
        }
        self.taps.clone_from(&f.taps);
        std::mem::swap(&mut self.conv.ir, &mut f.conv.ir);
        true
    }
    fn prepare(&mut self, channels: usize) {
        self.conv.prepare(channels);
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        self.conv.process(buf);
    }
    fn tail(&self) -> usize {
        self.taps.len() + self.conv.latency()
    }
}

/// Studio reverb: pre-delay, early reflections and a damped diffuse tail.
pub struct StudioReverb {
    pre: Vec<Vec<f32>>,
    pre_len: usize,
    pos: usize,
    taps: Vec<(usize, f32)>,
    /// Each tap's delay playing now (the pre-delay first): they glide to `taps` (a moved
    /// pre-delay jumped where the reverb was fed from, and clicked; ISSUES #801).
    taps_now: [f32; 8],
    k: f32,
    early: f32,
    tail: Freeverb,
    wet: f32,
    dry: f32,
    scratch: Vec<Vec<f32>>,
}

impl StudioReverb {
    #[allow(clippy::too_many_arguments)] // the effect's settings, as stored
    pub fn new(
        rate: f32,
        decay: f32,
        predelay_ms: f32,
        damping: f32,
        width: f32,
        early: f32,
        dry: f32,
        wet: f32,
    ) -> Self {
        let pre_len = ((predelay_ms.clamp(0.0, 500.0) / 1000.0) * rate) as usize + 1;
        let taps = [7.0, 11.0, 17.0, 23.0, 31.0, 41.0]
            .iter()
            .enumerate()
            .map(|(i, ms)| {
                (
                    ((ms * (1.0 + decay * 0.5) / 1000.0) * rate) as usize,
                    0.7f32.powi(i as i32 + 1),
                )
            })
            .collect::<Vec<(usize, f32)>>();
        // the line reaches the farthest early reflection after the pre-delay: at 176.4/192 kHz
        // the late taps ran past it and piled up on one point (REVIEW item 250)
        let farthest = taps.iter().map(|t| t.0).max().unwrap_or(0);
        // the line sized for the longest pre-delay (500 ms) and decay (1.0), whatever they are
        // now: a size that followed them made an automated Decay or Pre-delay rebuild the
        // reverb at every step, cutting its tail (ISSUES.md #528)
        let most = ((500.0 / 1000.0) * rate) as usize + 1 + (((41.0 * 1.5) / 1000.0) * rate) as usize;
        StudioReverb {
            pre: vec![],
            pre_len: most.max(((500.0 / 1000.0) * rate) as usize + 1 + 2400).max(pre_len + farthest),
            pos: 0,
            taps,
            taps_now: [0.0; 8],
            k: crate::dsp::glide_coef(rate),
            early: early.clamp(0.0, 1.0),
            tail: Freeverb::new(
                rate,
                decay.clamp(0.0, 1.0),
                damping.clamp(0.0, 1.0),
                width.clamp(0.0, 1.0),
                1.0,
            ),
            wet: wet.clamp(0.0, 1.0),
            dry: dry.clamp(0.0, 1.0),
            scratch: vec![],
        }
        .with_pre(pre_len)
    }
    fn with_pre(mut self, pre_len: usize) -> Self {
        self.taps.insert(0, (pre_len, 1.0));
        self.taps.truncate(self.taps_now.len());
        for (now, t) in self.taps_now.iter_mut().zip(&self.taps) {
            *now = t.0 as f32;
        }
        self
    }

    /// For tests: whether every reflection is read from inside the line.
    #[cfg(test)]
    pub fn reflections_fit(&self) -> bool {
        let len = self.pre_len + 4000;
        let pre = self.taps[0].0;
        self.taps.iter().skip(1).all(|(d, _)| d + pre < len - 1)
    }
}

impl Processor for StudioReverb {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<StudioReverb>() else {
            return false;
        };
        if f.pre_len != self.pre_len || f.taps.len() != self.taps.len() {
            return false;
        }
        self.taps.clone_from(&f.taps);
        self.early = f.early;
        self.wet = f.wet;
        self.dry = f.dry;
        self.tail.retune(&f.tail)
    }
    fn prepare(&mut self, channels: usize) {
        let len = self.pre_len + 4000;
        ensure(&mut self.pre, channels, || vec![0.0; len]);
        ensure(&mut self.scratch, channels, || Vec::with_capacity(PREPARED_BLOCK));
        self.tail.prepare(channels);
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        let len = self.pre_len + 4000;
        ensure(&mut self.pre, buf.len(), || vec![0.0; len]);
        // never shrunk: fewer channels use the first ones (a shrink freed one here)
        ensure(&mut self.scratch, buf.len(), Vec::new);
        let base = self.pos;
        let taps = self.taps.len().min(self.taps_now.len());
        let mut after = self.taps_now;
        for (ci, c) in buf.iter().enumerate() {
            let line = &mut self.pre[ci];
            let s = &mut self.scratch[ci];
            s.clear();
            let mut p = base;
            // every channel glides the same way from the block's start
            let mut now = self.taps_now;
            let most = (len - 1) as f32;
            for x in c.iter().take(n) {
                line[p] = *x;
                for (t, (d, _)) in now.iter_mut().zip(&self.taps).take(taps) {
                    crate::dsp::glide(t, *d as f32, self.k, 1.0);
                }
                // pre-delayed signal feeds the tail; early reflections are added on top
                let rd = |d: f32| crate::dsp::read_behind(line, p, d.min(most));
                let mut e = 0.0;
                for (t, (_, g)) in now.iter().zip(&self.taps).take(taps).skip(1) {
                    e += rd(t + now[0]) * g;
                }
                s.push(rd(now[0]) + e * self.early * 0.3);
                p = (p + 1) % len;
            }
            after = now;
        }
        self.taps_now = after;
        self.pos = (base + n) % len;
        let mut wet = std::mem::take(&mut self.scratch);
        let nch = buf.len().min(wet.len());
        self.tail.process(&mut wet[..nch]);
        for (c, w) in buf.iter_mut().zip(wet.iter()) {
            for (x, y) in c.iter_mut().zip(w.iter()) {
                *x = *x * self.dry + y * self.wet * 2.0;
            }
        }
        self.scratch = wet;
    }
    fn tail(&self) -> usize {
        96_000
    }
}

/// Synthetic impulse responses for the convolution reverb (decaying filtered noise).
pub fn synthetic_ir(rate: f32, kind: u8) -> Vec<Vec<f32>> {
    let (secs, bright) = match kind {
        0 => (0.5, 0.6),  // small room
        1 => (1.6, 0.5),  // medium hall
        2 => (3.5, 0.45), // large hall
        3 => (2.2, 0.8),  // plate
        _ => (6.0, 0.35), // cathedral
    };
    let n = (secs * rate) as usize;
    let mut seed = 0x2545F4914F6CDD1Du64.wrapping_add(kind as u64);
    let mut out = vec![vec![0.0f32; n]; 2];
    for ch in out.iter_mut() {
        let mut lp = 0.0f32;
        for (i, s) in ch.iter_mut().enumerate() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let w = ((seed >> 11) as f64 / (1u64 << 53) as f64) as f32 * 2.0 - 1.0;
            let t = i as f32 / rate;
            // darker as it decays
            let a = bright * (-t * 1.5).exp() + 0.05;
            lp += a * (w - lp);
            *s = lp * (-6.9 * t / secs).exp();
        }
    }
    // normalise energy
    let e: f32 = out
        .iter()
        .flat_map(|c| c.iter())
        .map(|v| v * v)
        .sum::<f32>()
        .sqrt()
        .max(1e-6);
    for c in out.iter_mut() {
        for s in c.iter_mut() {
            *s /= e;
        }
    }
    out
}

/// The impulse response cut into blocks, each block's spectrum (`block` + 1 bins, real and
/// imaginary parts apart so the multiply-adds run as plain float loops): `[channel][block]`.
pub struct IrParts {
    block: usize,
    re: Vec<Vec<Vec<f32>>>,
    im: Vec<Vec<Vec<f32>>>,
    /// The response after its first `TAIL_BLOCK` samples, in pieces of `TAIL_BLOCK` (a long
    /// room: the tail costs far fewer multiply-adds in big pieces, and it is heard late enough
    /// for their longer wait).
    tail: Option<std::sync::Arc<IrParts>>,
}

impl IrParts {
    /// Cuts `ir` into `block`-sample pieces and takes each piece's spectrum (zero-padded to
    /// twice the block, for overlap-save).
    pub fn new(ir: &[Vec<f32>], block: usize) -> IrParts {
        use num_complex::Complex;
        let n = 2 * block;
        let bins = block + 1;
        let fwd = crate::fft::forward(n);
        let mut buf = vec![Complex::new(0.0f32, 0.0); n];
        let (mut re, mut im) = (Vec::new(), Vec::new());
        for c in ir {
            let parts = c.len().div_ceil(block).max(1);
            let (mut cr, mut ci) = (Vec::with_capacity(parts), Vec::with_capacity(parts));
            for p in 0..parts {
                buf.iter_mut().for_each(|z| *z = Complex::new(0.0, 0.0));
                for (z, x) in buf.iter_mut().zip(c.iter().skip(p * block).take(block)) {
                    z.re = *x;
                }
                fwd.process(&mut buf);
                cr.push(buf[..bins].iter().map(|z| z.re).collect::<Vec<f32>>());
                ci.push(buf[..bins].iter().map(|z| z.im).collect::<Vec<f32>>());
            }
            re.push(cr);
            im.push(ci);
        }
        IrParts { block, re, im, tail: None }
    }

    /// Like [`IrParts::new`], with a long response's tail cut off into big pieces: the first
    /// `2 × TAIL_BLOCK` samples in `block` pieces (heard after `block`), the rest in `TAIL_BLOCK`
    /// pieces. The same sound, in about half the work for a 6 s room. The tail starts two of its
    /// blocks in, so each of its blocks has a whole block of time to be worked out, a slice at a
    /// time (see `Convolver::slices`).
    pub fn split(ir: &[Vec<f32>], block: usize) -> IrParts {
        let len = ir.iter().map(|c| c.len()).max().unwrap_or(0);
        if block >= TAIL_BLOCK || len < 12 * TAIL_BLOCK {
            return IrParts::new(ir, block);
        }
        let cut = 2 * TAIL_BLOCK;
        let head: Vec<Vec<f32>> = ir.iter().map(|c| c[..c.len().min(cut)].to_vec()).collect();
        let rest: Vec<Vec<f32>> = ir.iter().map(|c| c.get(cut..).map(|t| t.to_vec()).unwrap_or_default()).collect();
        let mut parts = IrParts::new(&head, block);
        parts.tail = Some(std::sync::Arc::new(IrParts::new(&rest, TAIL_BLOCK)));
        parts
    }

    fn parts(&self) -> usize {
        self.re.iter().map(|c| c.len()).max().unwrap_or(0)
    }

    /// How long the whole response is, in samples (its pieces, the tail's too).
    fn length(&self) -> usize {
        self.parts() * self.block + self.tail.as_ref().map(|t| t.length()).unwrap_or(0)
    }
}

/// The piece size of a long response's tail (see [`IrParts::split`]).
const TAIL_BLOCK: usize = 16384;

/// The convolution reverb's rooms, cut and transformed once per room and rate and shared by
/// every instance (a mix change, a new preview, a second track).
pub fn preset_parts(rate: f32, kind: u8) -> std::sync::Arc<IrParts> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};
    type Rooms = Mutex<HashMap<(u32, u8), Arc<IrParts>>>;
    static CACHE: OnceLock<Rooms> = OnceLock::new();
    // kinds past the last room are the cathedral: one cache entry for them all (REVIEW item 251)
    let kind = kind.min(4);
    let key = (rate.round().max(1.0) as u32, kind);
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(p) = cache.lock().ok().and_then(|c| c.get(&key).cloned()) {
        return p;
    }
    let parts = Arc::new(IrParts::split(&synthetic_ir(rate, kind), CONV_BLOCK));
    if let Ok(mut c) = cache.lock() {
        c.insert(key, parts.clone());
    }
    parts
}

/// The convolution reverb's block: its latency, and the size of each piece of the response.
const CONV_BLOCK: usize = 2048;

/// Convolution reverb by uniformly partitioned overlap-save: the response in `block`-sample
/// pieces, each block of input transformed once and kept in a frequency-domain delay line, and
/// every output block the sum of the last blocks' spectra times the pieces'. A 6 s cathedral
/// no longer transforms 512k points for every 4096 samples. Adds `block` samples latency.
pub struct Convolver {
    ir: std::sync::Arc<IrParts>,
    /// The room it plays (`None` for a response given as samples), so a mix change keeps it.
    kind: Option<u8>,
    fwd: std::sync::Arc<crate::fft::Fft>,
    inv: std::sync::Arc<crate::fft::Fft>,
    ch: Vec<ConvCh>,
    mix: f32,
    work: Vec<num_complex::Complex<f32>>,
    /// A long response's tail, run in big pieces (its own output, the tail alone, comes out on
    /// time: it starts as late as its pieces wait), delayed by `block` to meet the head's.
    tail: Option<Box<Convolver>>,
    tail_q: Vec<std::collections::VecDeque<f32>>,
    tbuf: Vec<Vec<f32>>,
    /// How much of the current block every channel holds.
    fill: usize,
    /// A block's spectrum and the two channels' sums, kept between blocks: made every block,
    /// they allocated on the audio thread (REVIEW item 38).
    spec: Vec<num_complex::Complex<f32>>,
    acc: [(Vec<f32>, Vec<f32>); 2],
    /// A long response's tail (`IrParts::split`): each block's output is worked out over the
    /// block after it, a few pieces at each call, and plays the block after that (two blocks
    /// late, which the tail's start two blocks into the response makes up). Worked out whole when
    /// its block filled, every 32nd 512-frame block took 1.2 ms at 192 kHz, all of a session's
    /// reverbs in the same block (ISSUES #805).
    slices: bool,
    /// The pieces of the block being worked out already summed (`None`: none being worked out).
    job: Option<usize>,
    /// Sliced: the block being worked out waits for its forward transform (made at `phase`).
    fft_due: bool,
    /// Sliced: how far into the block after its own this instance transforms a filled block;
    /// it then sums its pieces over the next half block and transforms back. Each instance has
    /// its own (`next_phase`), so a session's reverbs, which fill their blocks together, do
    /// their transforms on different calls (ISSUES #817). The same work in the same order: the
    /// sound does not change, only the call it is done in.
    phase: usize,
    /// For tests: pieces summed so far, every channel's counted once, and transforms made (a
    /// pair's forward or inverse).
    #[cfg(test)]
    pub summed: usize,
    #[cfg(test)]
    pub ffts: usize,
}

#[derive(Clone)]
struct ConvCh {
    /// The last two blocks of input (overlap-save); the first is also the dry sound, one
    /// block late as the wet sound is.
    input: Vec<f32>,
    /// The spectra of the last blocks of input, newest at `head`.
    fdl_re: Vec<Vec<f32>>,
    fdl_im: Vec<Vec<f32>>,
    head: usize,
    /// The wet sound of the block now playing (worked out when the block before it filled).
    out: Vec<f32>,
    /// Sliced (`Convolver::slices`): the sums of the block being worked out (real and imaginary
    /// parts), and its result, which plays after the block now playing.
    acc_re: Vec<f32>,
    acc_im: Vec<f32>,
    next: Vec<f32>,
    /// Sliced: the two blocks of input as they were when the block filled, for the forward
    /// transform made later (`Convolver::phase`).
    snap: Vec<f32>,
}

impl Convolver {
    /// A response in the reverb's own block size (the tests' way in; the app uses rooms and
    /// the FFT Filter's own block).
    #[cfg(test)]
    pub fn new(ir: Vec<Vec<f32>>, mix: f32) -> Self {
        Self::with_block(ir, CONV_BLOCK, mix)
    }

    /// A response cut into `block`-sample pieces (the latency); a power of two.
    pub fn with_block(ir: Vec<Vec<f32>>, block: usize, mix: f32) -> Self {
        let block = block.clamp(16, 1 << 16).next_power_of_two();
        Self::with_parts(std::sync::Arc::new(IrParts::split(&ir, block)), None, mix)
    }

    /// One of the built-in rooms (shared, see [`preset_parts`]).
    pub fn preset(rate: f32, kind: u8, mix: f32) -> Self {
        Self::with_parts(preset_parts(rate, kind), Some(kind), mix)
    }

    fn with_parts(ir: std::sync::Arc<IrParts>, kind: Option<u8>, mix: f32) -> Self {
        let n = 2 * ir.block;
        let tail = ir.tail.clone().map(|t| {
            let mut c = Convolver::with_parts(t, None, 1.0);
            c.slices = true;
            c.phase = next_phase(c.ir.block);
            Box::new(c)
        });
        Convolver {
            fwd: crate::fft::forward(n),
            inv: crate::fft::inverse(n),
            ir,
            kind,
            ch: vec![],
            mix: mix.clamp(0.0, 1.0),
            work: vec![],
            tail,
            tail_q: vec![],
            tbuf: vec![],
            fill: 0,
            spec: vec![],
            acc: [(vec![], vec![]), (vec![], vec![])],
            slices: false,
            job: None,
            fft_due: false,
            phase: 0,
            #[cfg(test)]
            summed: 0,
            #[cfg(test)]
            ffts: 0,
        }
    }

    /// The spectrum of channel `ci`'s newest block into its delay line, and the sum of its
    /// recent blocks times the response's pieces (`bins` values, real and imaginary apart),
    /// into `ar` and `ai` (kept, so nothing is allocated).
    fn accumulate(ir: &IrParts, ch: &mut ConvCh, ci: usize, x: impl Fn(usize) -> num_complex::Complex<f32>, ar: &mut Vec<f32>, ai: &mut Vec<f32>) {
        let bins = ir.block + 1;
        Self::push_spectrum(ir, ch, x);
        ar.clear();
        ar.resize(bins, 0.0);
        ai.clear();
        ai.resize(bins, 0.0);
        Self::sum_parts(ir, ch, ci, ar, ai, 0, usize::MAX);
    }

    /// Channel `ch`'s newest block's spectrum into its delay line.
    fn push_spectrum(ir: &IrParts, ch: &mut ConvCh, x: impl Fn(usize) -> num_complex::Complex<f32>) {
        let parts = ir.parts();
        ch.head = (ch.head + 1) % parts;
        for k in 0..=ir.block {
            let v = x(k);
            ch.fdl_re[ch.head][k] = v.re;
            ch.fdl_im[ch.head][k] = v.im;
        }
    }

    /// Add pieces `from..to` of the response times the matching blocks of the delay line into
    /// `ar` and `ai`.
    fn sum_parts(ir: &IrParts, ch: &ConvCh, ci: usize, ar: &mut [f32], ai: &mut [f32], from: usize, to: usize) {
        let bins = ir.block + 1;
        let parts = ir.parts();
        let irc = ci % ir.re.len().max(1);
        let (hre, him) = (&ir.re[irc], &ir.im[irc]);
        for p in from..to.min(hre.len()) {
            let slot = (ch.head + parts - p) % parts;
            let (xr, xi) = (&ch.fdl_re[slot][..bins], &ch.fdl_im[slot][..bins]);
            let (hr, hi) = (&hre[p][..bins], &him[p][..bins]);
            for k in 0..bins {
                ar[k] += xr[k] * hr[k] - xi[k] * hi[k];
                ai[k] += xr[k] * hi[k] + xi[k] * hr[k];
            }
        }
    }

    /// For tests: the tail's convolver (a long room's).
    #[cfg(test)]
    pub fn tail_conv(&self) -> Option<&Convolver> {
        self.tail.as_deref()
    }

    /// For tests: the transforms (a pair's forward or inverse) the tail made so far.
    #[cfg(test)]
    pub fn tail_ffts(&self) -> usize {
        self.tail.as_ref().map_or(0, |t| t.ffts)
    }

    /// For tests: the pieces of the response one block sums.
    #[cfg(test)]
    pub fn piece_count(&self) -> usize {
        self.ir.parts()
    }

    /// A block of channels `c0` and `c1` (when there is one) is in: one transform carries both
    /// (the first in the real part, the second in the imaginary part) there and back.
    fn block_out_pair(&mut self, c0: usize, c1: Option<usize>) {
        let b = self.ir.block;
        let n = 2 * b;
        let mut work = std::mem::take(&mut self.work);
        forward_pair(&self.fwd, &mut work, &self.ch[c0].input, c1.map(|c| self.ch[c].input.as_slice()));
        let mut spec = std::mem::take(&mut self.spec);
        spec.clear();
        spec.extend_from_slice(&work);
        let [mut a0, mut a1] = std::mem::take(&mut self.acc);
        Self::accumulate(&self.ir, &mut self.ch[c0], c0, |k| crate::fft::unpack_pair(&spec, k).0, &mut a0.0, &mut a0.1);
        if let Some(c) = c1 {
            Self::accumulate(&self.ir, &mut self.ch[c], c, |k| crate::fft::unpack_pair(&spec, k).1, &mut a1.0, &mut a1.1);
        }
        inverse_pair(&self.inv, &mut work, b, (&a0.0, &a0.1), c1.map(|_| (a1.0.as_slice(), a1.1.as_slice())));
        // overlap-save: the second half is the clean result; the current block becomes the
        // previous one
        for (slot, c) in [Some(c0), c1].into_iter().enumerate() {
            let Some(c) = c else { continue };
            let ch = &mut self.ch[c];
            write_half(&work, b, slot, &mut ch.out);
            ch.input.copy_within(b..n, 0);
        }
        self.work = work;
        self.spec = spec;
        self.acc = [a0, a1];
    }
}

/// `a` (and `b`, in the imaginary part, when given) into `work` and transformed forward: one
/// transform carries two channels.
fn forward_pair(fwd: &crate::fft::Fft, work: &mut Vec<num_complex::Complex<f32>>, a: &[f32], b: Option<&[f32]>) {
    use num_complex::Complex;
    work.clear();
    match b {
        Some(bb) => work.extend(a.iter().zip(bb.iter()).map(|(x, y)| Complex::new(*x, *y))),
        None => work.extend(a.iter().map(|x| Complex::new(*x, 0.0))),
    }
    fwd.process(work);
}

/// Two channels' summed spectra (`y0`, and `y1` when given; real and imaginary parts apart, `b
/// + 1` bins each) into `work` as one conjugate-symmetric pair, transformed back.
fn inverse_pair(inv: &crate::fft::Fft, work: &mut [num_complex::Complex<f32>], b: usize, y0: (&[f32], &[f32]), y1: Option<(&[f32], &[f32])>) {
    use num_complex::Complex;
    let n = 2 * b;
    let iu = Complex::new(0.0f32, 1.0);
    for k in 0..=b {
        let a = Complex::new(y0.0[k], y0.1[k]);
        let c = y1.map(|(re, im)| Complex::new(re[k], im[k])).unwrap_or_default();
        work[k] = a + iu * c;
        if k > 0 && k < b {
            work[n - k] = a.conj() + iu * c.conj();
        }
    }
    inv.process(work);
}

/// The clean half of an inverse pair (`slot` 0: the real part's channel, 1: the imaginary
/// part's) into `out`, scaled.
fn write_half(work: &[num_complex::Complex<f32>], b: usize, slot: usize, out: &mut [f32]) {
    let scale = 1.0 / (2 * b) as f32;
    for (o, z) in out.iter_mut().zip(work[b..2 * b].iter()) {
        *o = if slot == 0 { z.re } else { z.im } * scale;
    }
}

/// A new sliced tail's `phase` (see `Convolver::phase`): spread over the first half of the
/// block after its own by the golden ratio, so any number of instances fall apart evenly.
fn next_phase(block: usize) -> usize {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let k = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let frac = (k.wrapping_mul(2_654_435_761) % 4096) as usize;
    frac * (block / 2) / 4096
}

impl Convolver {
    /// Sliced: a block filled. The one being worked out is finished (what is left of it) and
    /// plays from now on; the new block is kept as it is, to be transformed at `phase`, and its
    /// pieces summed after it.
    fn slice_start(&mut self) {
        self.slice_finish();
        let (b, n) = (self.ir.block, 2 * self.ir.block);
        for ch in self.ch.iter_mut() {
            std::mem::swap(&mut ch.out, &mut ch.next);
            ch.snap.copy_from_slice(&ch.input);
            ch.input.copy_within(b..n, 0);
        }
        self.fft_due = true;
        self.job = Some(0);
    }

    /// Sliced: the kept block transformed, its spectrum into each channel's delay line, the
    /// sums started.
    fn slice_forward(&mut self) {
        let nc = self.ch.len();
        let mut work = std::mem::take(&mut self.work);
        let mut c = 0;
        while c < nc {
            let pair = (c + 1 < nc).then_some(c + 1);
            forward_pair(&self.fwd, &mut work, &self.ch[c].snap, pair.map(|d| self.ch[d].snap.as_slice()));
            #[cfg(test)]
            {
                self.ffts += 1;
            }
            Self::push_spectrum(&self.ir, &mut self.ch[c], |k| crate::fft::unpack_pair(&work, k).0);
            if let Some(d) = pair {
                Self::push_spectrum(&self.ir, &mut self.ch[d], |k| crate::fft::unpack_pair(&work, k).1);
            }
            c += 2;
        }
        for ch in self.ch.iter_mut() {
            ch.acc_re.iter_mut().for_each(|v| *v = 0.0);
            ch.acc_im.iter_mut().for_each(|v| *v = 0.0);
        }
        self.work = work;
        self.fft_due = false;
    }

    /// Sliced: `fill` frames into the block after the one being worked out: its transform once
    /// `phase` is reached, then its pieces summed up to the share of the half block after
    /// `phase` that `fill` stands for, and the transform back once all are in.
    fn slice_advance(&mut self, fill: usize) {
        let Some(done) = self.job else { return };
        if self.fft_due {
            if fill < self.phase {
                return;
            }
            self.slice_forward();
        }
        let parts = self.ir.parts();
        let span = (self.ir.block / 2).max(1);
        let want = (parts * fill.saturating_sub(self.phase)).div_ceil(span).min(parts);
        self.sum_to(done, want);
    }

    /// Sliced: pieces `done..want` of the block being worked out summed (the transform back
    /// once all are in).
    fn sum_to(&mut self, done: usize, want: usize) {
        let parts = self.ir.parts();
        if want > done {
            #[cfg(test)]
            {
                self.summed += want - done;
            }
            for (ci, ch) in self.ch.iter_mut().enumerate() {
                let (mut ar, mut ai) = (std::mem::take(&mut ch.acc_re), std::mem::take(&mut ch.acc_im));
                Self::sum_parts(&self.ir, ch, ci, &mut ar, &mut ai, done, want);
                ch.acc_re = ar;
                ch.acc_im = ai;
            }
            self.job = Some(want);
        }
        if want >= parts {
            self.slice_back();
        }
    }

    /// Sliced: whatever is left of the block being worked out, now.
    fn slice_finish(&mut self) {
        let Some(done) = self.job else { return };
        if self.fft_due {
            self.slice_forward();
        }
        self.sum_to(done, self.ir.parts());
    }

    /// Sliced: the summed spectra back to sound, into each channel's `next`.
    fn slice_back(&mut self) {
        let b = self.ir.block;
        let nc = self.ch.len();
        let mut work = std::mem::take(&mut self.work);
        work.resize(2 * b, num_complex::Complex::default());
        let mut c = 0;
        while c < nc {
            let pair = (c + 1 < nc).then_some(c + 1);
            {
                let (y0, y1) = (&self.ch[c], pair.map(|d| &self.ch[d]));
                inverse_pair(&self.inv, &mut work, b, (&y0.acc_re, &y0.acc_im), y1.map(|y| (y.acc_re.as_slice(), y.acc_im.as_slice())));
            }
            #[cfg(test)]
            {
                self.ffts += 1;
            }
            for (slot, ch) in [Some(c), pair].into_iter().enumerate() {
                let Some(ch) = ch else { continue };
                write_half(&work, b, slot, &mut self.ch[ch].next);
            }
            c += 2;
        }
        self.work = work;
        self.job = None;
    }

    /// The frequency delay lines for `nc` channels (several MB for a long room). Every channel
    /// starts together, so they fill their blocks together (in pairs).
    fn fit_channels(&mut self, nc: usize) {
        let (parts, b) = (self.ir.parts(), self.ir.block);
        let bins = b + 1;
        self.ch = (0..nc)
            .map(|_| ConvCh {
                input: vec![0.0; 2 * b],
                fdl_re: vec![vec![0.0; bins]; parts],
                fdl_im: vec![vec![0.0; bins]; parts],
                head: 0,
                out: vec![0.0; b],
                acc_re: vec![0.0; bins],
                acc_im: vec![0.0; bins],
                next: vec![0.0; b],
                snap: vec![0.0; 2 * b],
            })
            .collect();
        self.fill = 0;
        self.job = None;
        self.fft_due = false;
    }
}

/// The most frames a block is expected to hold: what the late tail's buffers are made for.
const PREPARED_BLOCK: usize = 8192;

impl Processor for Convolver {
    fn latency(&self) -> usize {
        // sliced, a block's output plays one block later (see `slices`)
        if self.slices { 2 * self.ir.block } else { self.ir.block }
    }
    fn prepare(&mut self, channels: usize) {
        if self.ir.parts() == 0 || self.ir.re.is_empty() {
            return;
        }
        if self.ch.len() != channels {
            self.fit_channels(channels);
        }
        let (n, bins) = (2 * self.ir.block, self.ir.block + 1);
        self.work.reserve(n);
        self.spec.reserve(n);
        for (r, i) in self.acc.iter_mut() {
            r.reserve(bins);
            i.reserve(bins);
        }
        if let Some(tail) = self.tail.as_mut() {
            tail.prepare(channels);
            let b = self.ir.block;
            while self.tbuf.len() < channels {
                self.tbuf.push(Vec::with_capacity(PREPARED_BLOCK));
            }
            while self.tail_q.len() < channels {
                let mut q = std::collections::VecDeque::with_capacity(b + PREPARED_BLOCK);
                q.extend(std::iter::repeat_n(0.0, b));
                self.tail_q.push(q);
            }
        }
    }
    fn takes(&self, e: &crate::dsp::Effect) -> bool {
        matches!(e, crate::dsp::Effect::ConvolutionReverb { kind, .. } if Some(*kind) == self.kind)
    }
    fn update(&mut self, e: &crate::dsp::Effect) -> bool {
        // a new mix keeps the room and its tail; another room is built anew
        match e {
            crate::dsp::Effect::ConvolutionReverb { kind, mix } if Some(*kind) == self.kind => {
                self.mix = mix.clamp(0.0, 1.0);
                true
            }
            _ => false,
        }
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let parts = self.ir.parts();
        if parts == 0 || self.ir.re.is_empty() {
            return;
        }
        let b = self.ir.block;
        let nc = buf.len();
        if let Some(tail) = self.tail.as_mut() {
            self.tbuf.resize(nc, vec![]);
            for (t, c) in self.tbuf.iter_mut().zip(buf.iter()) {
                t.clear();
                t.extend_from_slice(c);
            }
            tail.process(&mut self.tbuf);
            while self.tail_q.len() < nc {
                self.tail_q.push(std::iter::repeat_n(0.0, b).collect());
            }
            for (q, t) in self.tail_q.iter_mut().zip(self.tbuf.iter()) {
                q.extend(t.iter().copied());
            }
        }
        if self.ch.len() != nc {
            self.fit_channels(nc);
        }
        let (wet_g, dry_g) = (self.mix, 1.0 - self.mix);
        let len = buf.iter().map(|c| c.len()).min().unwrap_or(0);
        let mut i = 0;
        while i < len {
            // as much as fits in the current block
            let f = self.fill;
            let take = (b - f).min(len - i);
            for (ci, bc) in buf.iter_mut().enumerate().take(nc) {
                let ch = &mut self.ch[ci];
                ch.input[b + f..b + f + take].copy_from_slice(&bc[i..i + take]);
                let late = self.tail_q.get_mut(ci);
                let mut late = late.map(|q| q.drain(..take.min(q.len())));
                for k in 0..take {
                    // the dry sound and the wet one, both a block late
                    let dry = ch.input[f + k];
                    let wet = ch.out[f + k] + late.as_mut().and_then(|d| d.next()).unwrap_or(0.0);
                    bc[i + k] = dry * dry_g + wet * wet_g;
                }
            }
            self.fill += take;
            if self.fill == b {
                self.fill = 0;
                if self.slices {
                    self.slice_start();
                } else {
                    #[cfg(test)]
                    {
                        self.summed += self.ir.parts();
                    }
                    let mut c = 0;
                    while c < nc {
                        self.block_out_pair(c, (c + 1 < nc).then_some(c + 1));
                        c += 2;
                    }
                }
            } else if self.slices {
                self.slice_advance(self.fill);
            }
            i += take;
        }
    }
    fn tail(&self) -> usize {
        self.ir.length() + self.ir.block
    }
}

/// Spectral processor modes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SpecMode {
    /// Tracks the noise floor continuously and subtracts it.
    Adaptive,
    /// Like Adaptive but only above `cutoff` (hiss).
    Hiss,
    /// Estimates the late reverberation from earlier frames and subtracts it.
    DeReverb,
}

/// Overlap-add STFT engine with per-bin gain rules (latency: one frame).
pub struct Spectral {
    mode: SpecMode,
    n: usize,
    hop: usize,
    win: Vec<f32>,
    fwd: std::sync::Arc<crate::fft::Fft>,
    inv: std::sync::Arc<crate::fft::Fft>,
    amount: f32,
    floor: f32,
    cut_bin: usize,
    ch: Vec<SpecCh>,
    work: Vec<num_complex::Complex<f32>>,
    /// The two channels' new spectra, kept between frames (made every hop, they allocated on
    /// the audio thread; REVIEW item 38).
    ys: (Vec<num_complex::Complex<f32>>, Vec<num_complex::Complex<f32>>),
}

#[derive(Clone, Default)]
struct SpecCh {
    input: Vec<f32>,
    fill: usize,
    acc: Vec<f32>,
    outq: std::collections::VecDeque<f32>,
    noise: Vec<f32>,
    hist: Vec<f32>,
    prev_gain: Vec<f32>,
    frames: u64,
}

impl Spectral {
    pub fn new(rate: f32, mode: SpecMode, amount: f32, reduce_db: f32, cutoff_hz: f32) -> Self {
        let n = 2048;
        Spectral {
            mode,
            n,
            hop: n / 4,
            win: crate::dsp::hann(n),
            fwd: crate::fft::forward(n),
            inv: crate::fft::inverse(n),
            amount: amount.clamp(0.0, 2.0),
            floor: undb(-reduce_db.abs()),
            cut_bin: ((cutoff_hz / (rate * 0.5)) * (n / 2) as f32).clamp(0.0, (n / 2) as f32)
                as usize,
            ch: vec![],
            work: vec![],
            ys: (vec![], vec![]),
        }
    }

    /// The gain of bin `k` of channel `c` at magnitude `mag` (the mode's rule, smoothed with
    /// the bin's last gain).
    fn gain(&self, c: &mut SpecCh, k: usize, mag: f32, warm: bool) -> f32 {
        let g = match self.mode {
            SpecMode::Adaptive | SpecMode::Hiss => {
                // minimum-tracking noise estimate: falls fast, rises slowly
                let nz = &mut c.noise[k];
                if warm || mag < *nz {
                    *nz = if warm { mag } else { 0.7 * *nz + 0.3 * mag };
                } else {
                    *nz *= 1.0035;
                }
                if self.mode == SpecMode::Hiss && k < self.cut_bin {
                    1.0
                } else if mag > 1e-12 {
                    ((mag - *nz * self.amount * 2.0) / mag).max(self.floor)
                } else {
                    self.floor
                }
            }
            SpecMode::DeReverb => {
                // late reverb ~ smoothed past energy; keep what rises above it
                let h = &mut c.hist[k];
                let late = *h * 0.85;
                *h = 0.92 * *h + 0.08 * mag;
                if mag > 1e-12 {
                    ((mag - late * self.amount) / mag).max(self.floor)
                } else {
                    1.0
                }
            }
        };
        let g = 0.5 * g + 0.5 * c.prev_gain[k];
        c.prev_gain[k] = g;
        g
    }

    /// One frame of channels `c0` and `c1` (when there is one) through a single transform: the
    /// first in the real part, the second in the imaginary part. Both are real, so each one's
    /// spectrum comes apart from the other's by symmetry, takes its own gains, and the two go
    /// back together through one inverse transform (half the transforms of one per channel).
    fn frame_pair(&mut self, c0: usize, c1: Option<usize>) {
        use num_complex::Complex;
        let n = self.n;
        let half = n / 2;
        self.work.clear();
        {
            let a = &self.ch[c0].input;
            let zero = vec![0.0f32; 0];
            let b = c1.map(|c| &self.ch[c].input).unwrap_or(&zero);
            for (i, (&x, &w)) in a.iter().zip(&self.win).enumerate().take(n) {
                self.work.push(Complex::new(x * w, b.get(i).copied().unwrap_or(0.0) * w));
            }
        }
        self.fwd.process(&mut self.work);
        let mut chs = [std::mem::take(&mut self.ch[c0]), c1.map(|c| std::mem::take(&mut self.ch[c])).unwrap_or_default()];
        for c in chs.iter_mut() {
            c.frames += 1;
        }
        let warm = [chs[0].frames < 8, chs[1].frames < 8];
        let i_unit = Complex::new(0.0f32, 1.0);
        let (mut y0, mut y1) = std::mem::take(&mut self.ys);
        y0.clear();
        y0.resize(half + 1, Complex::new(0.0, 0.0));
        y1.clear();
        y1.resize(half + 1, Complex::new(0.0, 0.0));
        for k in 0..=half {
            let (x0, x1) = crate::fft::unpack_pair(&self.work, k);
            let g0 = self.gain(&mut chs[0], k, x0.norm(), warm[0]);
            y0[k] = x0 * g0;
            if c1.is_some() {
                let g1 = self.gain(&mut chs[1], k, x1.norm(), warm[1]);
                y1[k] = x1 * g1;
            }
        }
        for k in 0..=half {
            self.work[k] = y0[k] + i_unit * y1[k];
            if k > 0 && k < half {
                self.work[n - k] = y0[k].conj() + i_unit * y1[k].conj();
            }
        }
        self.inv.process(&mut self.work);
        let norm = 1.0 / (n as f32 * 1.5);
        for (slot, c) in chs.iter_mut().enumerate() {
            if slot == 1 && c1.is_none() {
                break;
            }
            for i in 0..n {
                let v = if slot == 0 { self.work[i].re } else { self.work[i].im };
                c.acc[i] += v * self.win[i] * norm;
            }
            let SpecCh { acc, outq, .. } = c;
            outq.extend(acc.drain(0..self.hop));
            acc.resize(n, 0.0);
        }
        self.ys = (y0, y1);
        let [a, b] = chs;
        self.ch[c0] = a;
        if let Some(c) = c1 {
            self.ch[c] = b;
        }
    }

    fn new_ch(&self) -> SpecCh {
        let n = self.n;
        let half = n / 2;
        let mut q = std::collections::VecDeque::new();
        q.extend(std::iter::repeat_n(0.0, n));
        SpecCh {
            input: vec![0.0; n],
            fill: 0,
            acc: vec![0.0; n],
            outq: q,
            noise: vec![0.0; half + 1],
            hist: vec![0.0; half + 1],
            prev_gain: vec![1.0; half + 1],
            frames: 0,
        }
    }
}

impl Processor for Spectral {
    fn prepare(&mut self, channels: usize) {
        if self.ch.len() != channels {
            // every channel starts together, so they reach each frame together (in pairs)
            self.ch = (0..channels).map(|_| self.new_ch()).collect();
        }
        // the frame's transform, the two spectra and the output queues at their full size
        let (n, half) = (self.n, self.n / 2);
        self.work.reserve(n);
        self.ys.0.reserve(half + 1);
        self.ys.1.reserve(half + 1);
        for c in self.ch.iter_mut() {
            c.outq.reserve(n + PREPARED_BLOCK);
        }
    }
    fn latency(&self) -> usize {
        // a frame to fill, then the overlap-add queue holds one frame less a hop (measured:
        // `delayed_effects_are_compensated_when_applied`)
        2 * self.n - self.hop
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = self.n;
        let hop = self.hop;
        let nch = buf.len();
        if self.ch.len() != nch {
            self.prepare(nch);
        }
        let len = buf.iter().map(|c| c.len()).min().unwrap_or(0);
        let mut i = 0;
        while i < len {
            // the samples up to the next frame go in at once: the window moves on by a whole
            // hop per frame (it moved by one sample per sample, shifting all 2048)
            let take = (hop - self.ch[0].fill).min(len - i);
            for (ci, c) in self.ch.iter_mut().enumerate() {
                c.input.copy_within(take.., 0);
                c.input[n - take..].copy_from_slice(&buf[ci][i..i + take]);
                c.fill += take;
            }
            if self.ch[0].fill >= hop {
                for c in self.ch.iter_mut() {
                    c.fill = 0;
                }
                let mut c = 0;
                while c < nch {
                    self.frame_pair(c, (c + 1 < nch).then_some(c + 1));
                    c += 2;
                }
            }
            for (ci, c) in self.ch.iter_mut().enumerate() {
                for s in buf[ci][i..i + take].iter_mut() {
                    *s = c.outq.pop_front().unwrap_or(0.0);
                }
            }
            i += take;
        }
    }
    fn tail(&self) -> usize {
        self.n * 2
    }
}

/// Click/pop remover: finds samples far off a local prediction and redraws them smoothly.
pub struct ClickRemover {
    sens: f32,
    /// Per channel, the input as it came (never repaired): the last `CLICK_CTX` samples already
    /// played, then the `CLICK_LOOK` held back.
    line: Vec<Vec<f32>>,
    /// Working buffers, kept between blocks.
    work: Vec<f32>,
    res: Vec<f32>,
    total: Vec<f64>,
}

/// Samples of the past the Click Remover looks at, and samples it holds back to look ahead:
/// a click is repaired before it is played, whatever the block size (a click in the last
/// samples of a playback block was heard unrepaired; REVIEW item 248).
const CLICK_CTX: usize = 192;

const CLICK_LOOK: usize = 256;

impl ClickRemover {
    pub fn new(sensitivity: f32) -> Self {
        ClickRemover {
            sens: sensitivity.clamp(0.05, 1.0),
            line: vec![],
            work: vec![],
            res: vec![],
            total: vec![],
        }
    }
}

impl Processor for ClickRemover {
    fn prepare(&mut self, channels: usize) {
        // each channel's line holds the past, the look-ahead and a block; the working buffers
        // one such stretch
        let most = CLICK_CTX + CLICK_LOOK + PREPARED_BLOCK;
        while self.line.len() < channels {
            let mut l = Vec::with_capacity(most);
            l.resize(CLICK_CTX + CLICK_LOOK, 0.0);
            self.line.push(l);
        }
        self.work.reserve(most);
        self.res.reserve(most);
        self.total.reserve(most + 1);
    }
    fn latency(&self) -> usize {
        CLICK_LOOK
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        ensure(&mut self.line, buf.len(), || vec![0.0; CLICK_CTX + CLICK_LOOK]);
        for (ci, c) in buf.iter_mut().enumerate() {
            let n = c.len();
            // the played past, the held-back samples and this block, all as they came in
            let line = &mut self.line[ci];
            line.extend_from_slice(c);
            self.work.clear();
            self.work.extend_from_slice(line);
            declick_with(&mut self.work, self.sens, &mut self.res, &mut self.total);
            // out: the held-back samples first, `CLICK_LOOK` late
            c.copy_from_slice(&self.work[CLICK_CTX..CLICK_CTX + n]);
            let keep = line.len() - (CLICK_CTX + CLICK_LOOK);
            line.drain(..keep);
        }
    }
}

/// Several processors in series (Guitar Suite, Mastering, Vocal Enhancer...).
pub struct Series(pub Vec<Box<dyn Processor>>);

impl Processor for Series {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Series>() else {
            return false;
        };
        // a chain of effects glides when every link does (same chain, new settings)
        if f.0.len() != self.0.len() {
            return false;
        }
        let mut ok = true;
        for (a, b) in self.0.iter_mut().zip(f.0.iter()) {
            ok &= a.retune(b.as_ref());
        }
        ok
    }
    fn prepare(&mut self, channels: usize) {
        for p in self.0.iter_mut() {
            p.prepare(channels);
        }
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        for p in self.0.iter_mut() {
            p.process(buf);
        }
    }
    fn tail(&self) -> usize {
        self.0.iter().map(|p| p.tail()).sum()
    }
}

/// A processor blended with the dry input: `mix` 0 is the input alone, 1 the processor alone.
/// The dry copy is kept between blocks (nothing allocated once playing).
pub struct DryWet {
    pub inner: Box<dyn Processor>,
    pub mix: f32,
    dry: Vec<Vec<f32>>,
}

impl DryWet {
    pub fn new(inner: Box<dyn Processor>, mix: f32) -> DryWet {
        let mix = crate::audio::fit_or(mix, 0.0, 1.0, 1.0);
        DryWet { inner, mix, dry: vec![] }
    }
}

impl Processor for DryWet {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<DryWet>() else {
            return false;
        };
        if !self.inner.retune(f.inner.as_ref()) {
            return false;
        }
        self.mix = f.mix;
        true
    }
    fn prepare(&mut self, channels: usize) {
        self.inner.prepare(channels);
        while self.dry.len() < channels {
            self.dry.push(Vec::with_capacity(PREPARED_BLOCK));
        }
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        if self.mix >= 1.0 {
            self.inner.process(buf);
            return;
        }
        ensure(&mut self.dry, buf.len(), Vec::new);
        for (d, b) in self.dry.iter_mut().zip(buf.iter()) {
            d.clear();
            d.extend_from_slice(b);
        }
        self.inner.process(buf);
        let (w, k) = (self.mix, 1.0 - self.mix);
        for (b, d) in buf.iter_mut().zip(&self.dry) {
            for (x, y) in b.iter_mut().zip(d) {
                *x = *x * w + *y * k;
            }
        }
    }
    fn latency(&self) -> usize {
        self.inner.latency()
    }
    fn tail(&self) -> usize {
        self.inner.tail()
    }
}

/// Simple drive stage (used in Guitar Suite).
pub struct Drive {
    pub k: f32,
}

impl Processor for Drive {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Drive>() else {
            return false;
        };
        self.k = f.k;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let norm = 1.0 / self.k.tanh().max(1e-3);
        for c in buf.iter_mut() {
            for s in c.iter_mut() {
                *s = (*s * self.k).tanh() * norm;
            }
        }
    }
}

/// Harmonic exciter: adds a little saturated high band.
pub struct Exciter {
    hp: Biquad,
    st: Vec<BqState>,
    amount: f32,
}

impl Exciter {
    pub fn new(rate: f32, amount: f32) -> Self {
        Exciter {
            hp: Biquad::new(
                FilterKind::HighPass,
                rate,
                3000.0_f32.min(rate * 0.4),
                0.707,
                0.0,
            ),
            st: vec![],
            amount: amount.clamp(0.0, 1.0),
        }
    }
}

impl Processor for Exciter {
    fn prepare(&mut self, channels: usize) {
        ensure(&mut self.st, channels, BqState::default);
    }
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Exciter>() else {
            return false;
        };
        self.hp = f.hp;
        self.amount = f.amount;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        ensure(&mut self.st, buf.len(), BqState::default);
        for (ci, c) in buf.iter_mut().enumerate() {
            for s in c.iter_mut() {
                let h = self.st[ci].run(&self.hp, *s);
                *s += (h * 4.0).tanh() * 0.25 * self.amount;
            }
        }
    }
}

/// Mid/side width control.
pub struct Widen {
    pub w: f32,
}

impl Processor for Widen {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Widen>() else {
            return false;
        };
        self.w = f.w;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        if buf.len() < 2 {
            return;
        }
        let (a, b) = buf.split_at_mut(1);
        for (l, r) in a[0].iter_mut().zip(b[0].iter_mut()) {
            let m = (*l + *r) * 0.5;
            let s = (*l - *r) * 0.5 * self.w;
            *l = m + s;
            *r = m - s;
        }
    }
}

/// Look-ahead-free loudness maximizer: gain then a soft ceiling.
pub struct Maximizer {
    pub gain: f32,
    pub ceiling: f32,
}

impl Processor for Maximizer {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Maximizer>() else {
            return false;
        };
        self.gain = f.gain;
        self.ceiling = f.ceiling;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        for c in buf.iter_mut() {
            for s in c.iter_mut() {
                let x = *s * self.gain / self.ceiling;
                *s = (if x.abs() < 0.8 {
                    x
                } else {
                    x.signum() * (0.8 + 0.2 * ((x.abs() - 0.8) / 0.2).tanh())
                }) * self.ceiling;
            }
        }
    }
}

#[derive(Clone, Copy)]
enum DynMode {
    Compress { threshold: f32, ratio: f32 },
}

/// 1.4.0's Single-band Compressor (its `Dynamics` in compress mode; the Noise Gate it also
/// played has no Classic).
struct Dynamics {
    mode: DynMode,
    att: f32,
    rel: f32,
    env: f32,
    gain: f32,
    makeup: f32,
}
impl Processor for Dynamics {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<Dynamics>() else {
            return false;
        };
        self.mode = f.mode;
        self.att = f.att;
        self.rel = f.rel;
        self.makeup = f.makeup;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = buf.first().map(|c| c.len()).unwrap_or(0);
        for i in 0..n {
            let lvl = buf.iter().map(|c| c[i].abs()).fold(0.0f32, f32::max);
            // peak envelope follower
            let k = if lvl > self.env { self.att } else { self.rel };
            self.env = lvl + k * (self.env - lvl);
            let env_db = crate::audio::db(self.env);
            let target = match self.mode {
                DynMode::Compress { threshold, ratio } => {
                    if env_db > threshold {
                        undb((threshold + (env_db - threshold) / ratio) - env_db)
                    } else {
                        1.0
                    }
                }
            };
            let k2 = if target < self.gain {
                self.att
            } else {
                self.rel
            };
            self.gain = target + k2 * (self.gain - target);
            let g = self.gain * self.makeup;
            for c in buf.iter_mut() {
                c[i] *= g;
            }
        }
    }
}

pub struct DynamicsProc {
    gate_thr: f32,
    comp: Comp,
    ceiling: f32,
    env: f32,
    gg: f32,
    att: f32,
    rel: f32,
    makeup: f32,
}

impl DynamicsProc {
    pub fn new(
        rate: f32,
        gate_db: f32,
        comp_db: f32,
        ratio: f32,
        ceiling_db: f32,
        makeup_db: f32,
    ) -> Self {
        DynamicsProc {
            gate_thr: gate_db,
            comp: Comp::new(rate, comp_db, ratio, 8.0, 150.0),
            ceiling: undb(ceiling_db),
            env: 0.0,
            gg: 1.0,
            att: coef(2.0, rate),
            rel: coef(120.0, rate),
            makeup: undb(crate::audio::fit(makeup_db, -150.0, 150.0)),
        }
    }
}

impl Processor for DynamicsProc {
    fn retune(&mut self, fresh: &dyn Processor) -> bool {
        let Some(f) = fresh.as_any().downcast_ref::<DynamicsProc>() else {
            return false;
        };
        self.gate_thr = f.gate_thr;
        self.comp.take_settings(&f.comp);
        self.ceiling = f.ceiling;
        self.att = f.att;
        self.rel = f.rel;
        self.makeup = f.makeup;
        true
    }
    fn process(&mut self, buf: &mut [Vec<f32>]) {
        let n = frames(buf);
        for i in 0..n {
            let lvl = buf.iter().map(|c| c[i].abs()).fold(0.0f32, f32::max);
            env_follow(&mut self.env, lvl, self.att, self.rel);
            // 1:3 downward expansion below the gate threshold
            let d = crate::audio::db(self.env);
            let target = if d < self.gate_thr {
                undb(((d - self.gate_thr) * 2.0).max(-80.0))
            } else {
                1.0
            };
            let k = if target < self.gg { self.att } else { self.rel };
            self.gg = target + k * (self.gg - target);
            let g = self.gg * self.comp.gain_for(lvl) * self.makeup;
            for c in buf.iter_mut() {
                c[i] = (c[i] * g).clamp(-self.ceiling, self.ceiling);
            }
        }
    }
}

// ---------------------------------------------------------------- tests

/// 1.4.0's own tests of the code above, back with it (they left with it in 1.5.0).
#[cfg(test)]
mod old_tests {
    use super::*;
    use crate::fx2::tests::tone;
    use crate::tests::{lcg, run_uneven};

    /// Partitioned convolution sounds as direct convolution does: a response several blocks long,
    /// noise in, the same samples out (after the latency), in every channel.
    #[test]
    fn a_long_room_with_its_tail_in_big_pieces_matches_direct_convolution() {
        // a response long enough to have its tail run in big pieces
        let mut rnd = lcg(777);
        let len = 200_000usize;
        let ir: Vec<Vec<f32>> = (0..2).map(|_| (0..len).map(|i| rnd() * (-(i as f32) / 30000.0).exp() * 0.05).collect()).collect();
        let n = 230_000usize;
        let x: Vec<Vec<f32>> = (0..2).map(|_| (0..n).map(|_| rnd()).collect()).collect();
        let mut c = super::Convolver::new(ir.clone(), 1.0);
        let lat = crate::dsp::Processor::latency(&c);
        let out = run_uneven(&mut c, &x, &[512, 3000, 777, 16384, 100]);
        assert!(crate::dsp::Processor::tail(&c) >= len, "its tail rings for the whole response");
        for ch in 0..2 {
            // across the head, the seam at 16384 and deep into the tail
            for t in (0..n - lat).step_by(1009).chain([16383, 16384, 16385, 32767, 32768, 32769, 49152, 70000, 139_999, 199_999, 210_000]) {
                let want: f64 = (0..=t.min(len - 1)).map(|k| ir[ch][k] as f64 * x[ch][t - k] as f64).sum();
                let got = out[ch][t + lat] as f64;
                assert!((got - want).abs() < 3e-3, "channel {ch}, sample {t}: {got} instead of {want}");
            }
        }
    }

    #[test]
    fn the_partitioned_convolver_matches_direct_convolution() {
        let mut rnd = lcg(12345);
        let ir: Vec<Vec<f32>> = (0..2).map(|_| (0..5000).map(|i| rnd() * (-(i as f32) / 1500.0).exp()).collect()).collect();
        let x: Vec<Vec<f32>> = (0..2).map(|_| (0..12000).map(|_| rnd()).collect()).collect();
        let mut c = super::Convolver::new(ir.clone(), 1.0);
        let lat = crate::dsp::Processor::latency(&c);
        // uneven buffers, as the audio thread hands them over
        let out = run_uneven(&mut c, &x, &[300, 1000, 4096, 17, 2048, 5000]);
        for ch in 0..2 {
            for t in (0..x[0].len() - lat).step_by(37) {
                let want: f32 = (0..=t.min(ir[ch].len() - 1)).map(|k| ir[ch][k] * x[ch][t - k]).sum();
                let got = out[ch][t + lat];
                assert!((got - want).abs() < 2e-3, "channel {ch}, sample {t}: {got} instead of {want}");
            }
        }
    }

    /// The FFT Filter's FIR gives what the plain sum of taps times past samples gives, across
    /// buffers of every size.
    #[test]
    fn the_fir_filter_matches_the_plain_sum() {
        let points = [(200.0, -12.0), (2000.0, 6.0), (9000.0, -3.0)];
        let mut fir = super::Fir::design(48000.0, &points, 255);
        let taps = fir.taps_for_test();
        // the taps are the windowed cosine sum of the drawn response (worked out through one
        // inverse transform)
        {
            let m = 512usize;
            let n = taps.len();
            let half = n / 2;
            let gain_at = |f: f32| {
                let lf = f.max(1.0).ln();
                let p: Vec<(f32, f32)> = points.to_vec();
                if f <= p[0].0 {
                    return crate::audio::undb(p[0].1);
                }
                for w in p.windows(2) {
                    if f <= w[1].0 {
                        let t = (lf - w[0].0.ln()) / (w[1].0.ln() - w[0].0.ln());
                        return crate::audio::undb(w[0].1 + (w[1].1 - w[0].1) * t.clamp(0.0, 1.0));
                    }
                }
                crate::audio::undb(p[p.len() - 1].1)
            };
            let mags: Vec<f32> = (0..=m).map(|k| gain_at(k as f32 / m as f32 * 24000.0)).collect();
            let pi = std::f32::consts::PI;
            for i in (0..n).step_by(7) {
                let x = i as f32 - half as f32;
                let mut acc = mags[0] + mags[m] * (pi * x).cos();
                for (k, &mg) in mags.iter().enumerate().take(m).skip(1) {
                    acc += 2.0 * mg * (pi * k as f32 * x / m as f32).cos();
                }
                let w = 0.42 - 0.5 * (2.0 * pi * i as f32 / (n - 1) as f32).cos() + 0.08 * (4.0 * pi * i as f32 / (n - 1) as f32).cos();
                let want = acc / (2.0 * m as f32) * w;
                assert!((taps[i] - want).abs() < 1e-4, "tap {i}: {} instead of {want}", taps[i]);
            }
        }
        // the reported latency is the convolver's block plus the taps' own centre (REVIEW item 241);
        // the plain sum below is the convolution, so it lines up after the block alone
        let lat = crate::dsp::Processor::latency(&fir) - taps.len() / 2;
        let x: Vec<f32> = (0..3000).map(|i| ((i * 7919) % 2003) as f32 / 1001.0 - 1.0).collect();
        let out = run_uneven(&mut fir, std::slice::from_ref(&x), &[100, 7, 512, 1, 999]).remove(0);
        for t in (0..x.len() - lat).step_by(13) {
            let want: f32 = (0..taps.len().min(t + 1)).map(|k| taps[k] * x[t - k]).sum();
            assert!((out[t + lat] - want).abs() < 1e-3, "sample {t}: {} instead of {want}", out[t + lat]);
        }
    }

    /// ISSUES #805: a long room's tail is worked out a slice at a time over the block after its own:
    /// at 192 kHz in 512-frame calls (the cathedral, a few seconds long), no call sums more than
    /// about twice its share of the tail's pieces (it summed them all in one call, every 32nd block,
    /// 1.2 ms; every reverb of a session in the same block). The sound is checked by
    /// `a_long_room_with_its_tail_in_big_pieces_matches_direct_convolution`.
    #[test]
    fn a_long_rooms_tail_is_worked_out_a_slice_at_a_time() {
        use crate::dsp::Processor;
        let mut c = super::Convolver::preset(192_000.0, 4, 0.4);
        c.prepare(2);
        let parts = c.tail_conv().expect("(a long room has a tail)").piece_count();
        assert!(parts > 20, "(enough pieces to spread: {parts})");
        let share = (parts * 512).div_ceil(16384);
        let mut most = 0;
        let mut total = 0;
        for k in 0..200 {
            let mut b = vec![vec![((k % 7) as f32 - 3.0) * 0.1; 512]; 2];
            let before = c.tail_conv().unwrap().summed;
            c.process(&mut b);
            let n = c.tail_conv().unwrap().summed - before;
            most = most.max(n);
            total += n;
        }
        assert!(total >= parts * 5, "(the tail was worked out: {total} pieces)");
        assert!(most <= 2 * share, "one 512-frame call summed {most} of the tail's {parts} pieces (its share is {share})");
    }

    /// ISSUES #817: a session's long-room reverbs fill their tail blocks together, but each does its
    /// transforms and sums at its own place in the block after: with 14 of them in 512-frame calls
    /// at 192 kHz the most work in any call (pieces summed, and each transform counted as four
    /// pieces) is at most twice the mean (they all did it in the same calls); and they sound
    /// exactly alike, sample for sample.
    #[test]
    fn several_long_rooms_spread_their_work_over_the_calls() {
        use crate::dsp::Processor;
        let mut rooms: Vec<super::Convolver> = (0..14).map(|_| super::Convolver::preset(192_000.0, 4, 0.4)).collect();
        for r in rooms.iter_mut() {
            r.prepare(2);
        }
        let work = |rs: &[super::Convolver]| -> usize { rs.iter().map(|r| r.tail_conv().map_or(0, |t| t.summed) + 4 * r.tail_ffts()).sum() };
        let ffts = |rs: &[super::Convolver]| -> usize { rs.iter().map(|r| r.tail_ffts()).sum() };
        let mut per_call = Vec::new();
        let mut transforms = Vec::new();
        let mut outs: Vec<Vec<f32>> = vec![Vec::new(); rooms.len()];
        for k in 0..160 {
            let input: Vec<Vec<f32>> = (0..2).map(|c| (0..512).map(|i| (((k * 512 + i) as f32) * 0.013 + c as f32).sin() * 0.3).collect()).collect();
            let before = work(&rooms);
            let t_before = ffts(&rooms);
            for (r, o) in rooms.iter_mut().zip(outs.iter_mut()) {
                let mut b = input.clone();
                r.process(&mut b);
                o.extend_from_slice(&b[0]);
            }
            per_call.push(work(&rooms) - before);
            transforms.push(ffts(&rooms) - t_before);
        }
        // from the first filled tail block on
        let steady = &per_call[32..];
        let mean = steady.iter().sum::<usize>() as f64 / steady.len() as f64;
        let most = *steady.iter().max().unwrap_or(&0) as f64;
        assert!(mean > 0.0, "(the tails worked)");
        assert!(most <= 2.0 * mean, "the most work in one call is {most} against a mean of {mean:.1}");
        // the transforms on their own (ISSUES #827): made at block fill, all 14 forward ones landed
        // in one call, which the total above hid
        let most_t = transforms.iter().max().copied().unwrap_or(0);
        assert!(most_t <= 4, "at most 4 transforms in one call, not {most_t}");
        assert!(outs.iter().all(|o| o.iter().zip(&outs[0]).all(|(a, b)| a.to_bits() == b.to_bits())), "every instance sounds the same");
    }

    /// REVIEW item 250: at 192 kHz every early reflection is read from inside the line.
    #[test]
    fn item250_reverb_reflections_fit_at_high_rates() {
        for rate in [44100.0, 96000.0, 176400.0, 192000.0] {
            let r = super::StudioReverb::new(rate, 1.0, 500.0, 0.5, 1.0, 0.5, 0.8, 0.3);
            assert!(r.reflections_fit(), "{rate}");
        }
    }

    /// REVIEW item 251: every kind past the last room shares the cathedral's cache entry.
    #[test]
    fn item251_convolution_rooms_share_one_entry() {
        let a = super::preset_parts(48000.0, 4);
        let b = super::preset_parts(48000.0, 200);
        assert!(std::sync::Arc::ptr_eq(&a, &b));
    }

    #[test]
    fn graphic_eq_cuts_its_band() {
        let mut g = graphic_bank(
            48000.0,
            &[0.0, 0.0, 0.0, 0.0, 0.0, -24.0, 0.0, 0.0, 0.0, 0.0],
            0.0,
        );
        let mut b = tone(48000, 1000.0);
        g.process(&mut b);
        let pk = b[0][24000..].iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(pk < 0.1, "1 kHz band cut: {pk}");
    }

    #[test]
    fn convolver_keeps_length_and_delays_by_one_block() {
        let ir = vec![vec![1.0f32, 0.0, 0.0], vec![1.0, 0.0, 0.0]];
        let mut c = Convolver::new(ir, 1.0);
        let mut b = vec![
            (0..10000)
                .map(|i| if i == 10 { 1.0 } else { 0.0 })
                .collect::<Vec<f32>>();
            2
        ];
        c.process(&mut b);
        assert_eq!(b[0].len(), 10000);
        let at = b[0].iter().position(|v| v.abs() > 0.5).unwrap_or(0);
        assert_eq!(at, 10 + c.latency());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::EffectSlot;

    fn extras() -> Vec<Effect> {
        Effect::all_defaults().into_iter().filter(|e| matches!(e, Effect::Extra(_))).collect()
    }

    fn named(name: &str) -> Effect {
        Effect::all_defaults().into_iter().find(|e| e.name() == name).unwrap_or_else(|| panic!("{name}"))
    }

    /// `e` over a test tone in 512-frame blocks, `ch` channels.
    fn run(e: &Effect, ch: usize, n: usize) -> Vec<Vec<f32>> {
        let mut p = e.make(48_000.0);
        let src: Vec<Vec<f32>> = (0..ch).map(|c| (0..n).map(|i| (i as f32 * (0.03 + c as f32 * 0.011)).sin() * 0.5 + if i % 3000 < 8 { 0.4 } else { 0.0 }).collect()).collect();
        let mut out = vec![Vec::with_capacity(n); ch];
        for pos in (0..n).step_by(512) {
            let m = 512.min(n - pos);
            let mut io: Vec<Vec<f32>> = src.iter().map(|c| c[pos..pos + m].to_vec()).collect();
            p.process(&mut io);
            for (o, b) in out.iter_mut().zip(io) {
                o.extend_from_slice(&b);
            }
        }
        out
    }

    /// Every pair of the table is there (craft's effect and its Extra, in every list of effects),
    /// each plays on its own engine, and the Extra has every setting craft's effect has.
    #[test]
    fn every_pair_is_there() {
        let all = Effect::all_defaults();
        assert_eq!(extras().len(), EXTRAS.len(), "one Extra per pair");
        for x in EXTRAS {
            assert_eq!(x.extra, format!("{} Classic", x.base));
            assert!(x.note.starts_with("AudioCraft's original"), "{}: {}", x.extra, x.note);
            assert!(x.base_note.starts_with(x.extra), "{}: craft's note names the Extra", x.base);
            let base = all.iter().find(|e| e.name() == x.base).unwrap_or_else(|| panic!("{}", x.base));
            let extra = all.iter().find(|e| e.name() == x.extra).unwrap_or_else(|| panic!("{}", x.extra));
            assert!(has_extra(base) && !has_extra(extra));
            assert_eq!(to_extra(base).as_ref(), Some(extra), "the Extra is its counterpart's defaults");
            assert!(base.make(48_000.0).as_any().downcast_ref::<crate::fxcraft::CraftFx>().is_some(), "{} plays on craft's effect", x.base);
            assert!(extra.make(48_000.0).as_any().downcast_ref::<ExtraProc>().is_some(), "{} plays the 1.4.0 code", x.extra);
            let paths = |e: &Effect| e.auto_params().into_iter().map(|p| p.0).collect::<Vec<_>>();
            let theirs = paths(extra);
            assert!(paths(base).iter().all(|p| theirs.contains(p)), "{}: every setting (and lane) of craft's effect", x.extra);
            assert_eq!(crate::mcp::effect_named(x.extra).as_ref(), Some(extra), "scripts and the assistant find {}", x.extra);
            assert!(crate::mcp::effect_list().iter().any(|n| n == x.extra));
            // the menus: under craft's entry, with the note as the tooltip
            assert_eq!(menu_extra(x.base).as_deref(), Some(x.extra));
            assert_eq!(crate::menus::effect_named(x.extra).as_ref(), Some(extra));
            assert_eq!(menu_note(x.extra), Some(x.note));
            assert_eq!(menu_note(x.base), Some(x.base_note));
        }
        // the graphic equalizer's three entries each have theirs, with their band count
        for n in [10, 20, 30] {
            let label = menu_extra(&format!("Graphic Equalizer ({n} Bands)")).expect("an Extra entry");
            assert_eq!(label, format!("Graphic Equalizer Classic ({n} Bands)"));
            match crate::menus::effect_named(&label) {
                Some(Effect::Extra(inner)) => assert!(matches!(*inner, Effect::GraphicEq { ref gains, .. } if gains.len() == n)),
                other => panic!("{label}: {other:?}"),
            }
            assert_eq!(menu_note(&label), for_base("Graphic Equalizer").map(|x| x.note));
        }
        // nothing else has one: an Extra is never nested, a plug-in has none
        assert!(extra_name(&named("Amplify")).is_none() && to_extra(&named("Reverb Classic")).is_none());
    }

    /// The notes say what is true of the settings: an Extra-only setting is the Extra's (at its
    /// 1.4.0 default) and not craft's effect's, and both notes name it; a note that says the
    /// Extra "has a" setting names one of these.
    #[test]
    fn notes_match_the_settings() {
        for o in OLD_ONLY {
            let base = named(o.base);
            let extra = to_extra(&base).expect("an Extra");
            let x = for_base(o.base).expect("a pair");
            let value = |e: &Effect| e.auto_params().into_iter().find(|p| p.0 == o.path).map(|p| p.2);
            assert_eq!(value(&extra), Some(o.default), "{} Extra has {} at its 1.4.0 default", o.base, o.label);
            if hidden_paths(&base).contains(&o.path) {
                assert_eq!(value(&base), None, "craft's {} has no {}", o.base, o.label);
            }
            assert!(x.note.contains(o.label) && x.base_note.contains(o.label.split(' ').next().unwrap_or(o.label)) || o.label == "Noise Reduction" && x.base_note.contains("amount"), "{}: both notes name {}", o.base, o.label);
        }
        for x in EXTRAS {
            for (i, _) in x.note.match_indices("Has a ") {
                let word = x.note[i + 6..].split(' ').next().unwrap_or("");
                assert!(OLD_ONLY.iter().any(|o| o.base == x.base && o.label == word), "{}: \"Has a {word}\" is not an Extra-only setting", x.extra);
            }
        }
    }

    /// An older session's Extra-only value stays with craft's effect, and its note says so.
    #[test]
    fn a_kept_old_value_shows_in_the_note() {
        let mut tube = named("Tube-modeled Compressor");
        assert!(!note(&tube).unwrap_or_default().contains("This session"), "nothing kept, nothing said");
        if let Some(d) = tube.num_mut("drive") {
            *d = 5.0;
        }
        assert!(tube.num_mut("drive").is_none(), "(craft's effect holds none until a session gives one)");
        if let Effect::TubeCompressor { drive, .. } = &mut tube {
            *drive = Some(5.0);
        }
        let n = note(&tube).expect("a note");
        assert!(n.ends_with("This session has a Drive of 5 for the Classic version."), "{n}");
        let mut hiss = named("Hiss Reduction");
        if let Effect::SpectralRepair { cutoff_hz, .. } = &mut hiss {
            *cutoff_hz = Some(6000.0);
        }
        assert!(note(&hiss).unwrap_or_default().contains("This session has an Above of 6000 Hz for the Classic version."));
        // and the Extra takes it over
        match to_extra(&tube) {
            Some(Effect::Extra(inner)) => assert!(matches!(*inner, Effect::TubeCompressor { drive: Some(d), .. } if d == 5.0)),
            other => panic!("{other:?}"),
        }
        // an Extra's own note is the table's, whatever it holds
        assert_eq!(note(&to_extra(&tube).unwrap()).as_deref(), for_base("Tube-modeled Compressor").map(|x| x.note));
        assert!(note(&named("Amplify")).is_none());
    }

    /// Each Extra has its command (as each effect has), whose doc is its note.
    #[test]
    fn every_extra_has_its_command() {
        for x in EXTRAS {
            let c = COMMANDS.iter().find(|c| c.title == x.extra).unwrap_or_else(|| panic!("{}", x.extra));
            assert_eq!(c.doc, x.note, "{}", c.id);
            assert!(crate::commands::find(c.id).is_some(), "{} is registered", c.id);
        }
        assert_eq!(COMMANDS.len(), EXTRAS.len() + 1);
        assert!(crate::commands::find("rack.use_extra_version").is_some());
    }

    /// docs/CRAFT-LIBS.md lists every pair with both notes as the table has them.
    #[test]
    fn the_notes_are_in_the_docs() {
        let doc = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/CRAFT-LIBS.md")).expect("the doc");
        for x in EXTRAS {
            let row = format!("| {} | {} | {} |", x.extra, x.note, x.base_note);
            assert!(doc.contains(&row), "docs/CRAFT-LIBS.md lacks the row\n{row}");
        }
    }

    /// Whatever a session, preset or assistant stored (NaN, infinite, huge, zero, odd lists and
    /// kinds), every Extra builds and plays finite sound, mono, stereo and in six channels.
    #[test]
    fn stored_values_never_upset_an_extra() {
        let wrap = |e: Effect| Effect::Extra(Box::new(e));
        let mut odd = vec![
            wrap(Effect::GraphicEq { gains: vec![], master_db: 0.0 }),
            wrap(Effect::GraphicEq { gains: vec![30.0; 40], master_db: 1e9 }),
            wrap(Effect::FftFilter { points: vec![] }),
            wrap(Effect::FftFilter { points: vec![(f32::NAN, 0.0), (1000.0, f32::INFINITY), (500.0, 6.0), (400.0, -6.0)] }),
            wrap(Effect::ParametricEq { bands: vec![], master_db: 0.0 }),
            wrap(Effect::ConvolutionReverb { kind: 255, mix: 0.5 }),
            wrap(Effect::VocalEnhancer { mode: 200 }),
            wrap(Effect::SpectralRepair { mode: 2, amount: 0.5, reduce_db: 12.0, cutoff_hz: None }),
            wrap(Effect::Phaser { stages: 0, rate: 1.0, depth: 1.0, feedback: 0.9, mix: 1.0 }),
            wrap(Effect::Phaser { stages: u32::MAX, rate: 1.0, depth: 1.0, feedback: 0.9, mix: 1.0 }),
        ];
        for e in extras() {
            for v in [f32::NAN, f32::INFINITY, -1e30, 1e30, 0.0] {
                let mut x = e.clone();
                for (path, ..) in e.auto_params() {
                    if let Some(n) = x.num_mut(&path) {
                        *n = v;
                    }
                }
                odd.push(x);
            }
        }
        for e in odd {
            for ch in [1, 2, 6] {
                let out = run(&e, ch, 4096);
                assert!(out.iter().flatten().all(|v| v.is_finite()), "{} ({ch} channels): {e:?}", e.name());
            }
        }
    }

    /// Every setting saved up to 1.4.0 (`tests/fixtures/effects-1.0.6.json`, the same form)
    /// becomes its Extra with every value, the Extra-only ones too, reads back the same, plays
    /// finite, and keeps each automatable setting of craft's effect.
    #[test]
    fn settings_saved_up_to_1_4_0_open_as_extras() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/effects-1.0.6.json");
        let raw: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(path).expect("the fixture")).expect("json");
        let mut n = 0;
        for was in raw {
            let e: Effect = serde_json::from_value(was.clone()).expect("reads");
            let Some(x) = to_extra(&e) else {
                continue;
            };
            n += 1;
            let Effect::Extra(inner) = &x else { unreachable!() };
            // the stored values, all of them (the old form is the counterpart's)
            let body = |v: &serde_json::Value| v.as_object().and_then(|o| o.values().next()).cloned().unwrap_or_default();
            let mine = body(&serde_json::to_value(inner.as_ref()).expect("json"));
            for (k, v) in body(&was).as_object().into_iter().flatten() {
                let a = v.as_f64().map(|f| f as f32);
                let b = mine[k].as_f64().map(|f| f as f32);
                assert!(a == b || v == &mine[k], "{}: {k} {v} -> {}", x.name(), mine[k]);
            }
            let back: Effect = serde_json::from_str(&serde_json::to_string(&x).expect("json")).expect("reads back");
            assert_eq!(back, x);
            assert!(run(&x, 2, 4096).iter().flatten().all(|v| v.is_finite()), "{}", x.name());
            let theirs: Vec<String> = x.auto_params().into_iter().map(|p| p.0).collect();
            assert!(e.auto_params().iter().all(|p| theirs.contains(&p.0)), "{}", x.name());
        }
        assert!(n >= 40, "every swapped effect of the fixture, twice: {n}");
    }

    /// A session with every Extra saves and opens with each one as it was.
    #[test]
    fn sessions_keep_their_extras() {
        let dir = std::env::temp_dir().join(format!("audiocraft-extras-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("extras.acsession");
        let fx: Vec<Effect> = extras()
            .into_iter()
            .map(|mut e| {
                for (path, _, v, lo, hi) in e.auto_params() {
                    e.set_auto_param(&path, if (v - hi).abs() > 1e-3 { lo + (hi - lo) * 0.3 } else { lo });
                }
                e
            })
            .collect();
        let mut s = crate::session::Session::new("Extras", 48_000, 0);
        for chunk in fx.chunks(crate::rack::MAX_SLOTS) {
            let i = s.add_track(true);
            s.tracks[i].rack = chunk.iter().cloned().map(EffectSlot::new).collect();
        }
        s.path = Some(file.clone());
        let mut h = crate::tests_app::Harness::new(false, true);
        h.app.session = Some(s);
        h.app.save_session(false);
        let mut h = crate::tests_app::Harness::new(false, true);
        h.app.try_load_session(&file).expect("opens");
        let loaded: Vec<Effect> = h.app.session.as_ref().unwrap().tracks.iter().flat_map(|t| t.rack.iter().map(|e| e.effect.clone())).collect();
        assert_eq!(loaded, fx, "every Extra, every value");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// "Use the Extra Version" on a rack's craft effect: its Extra in the same slot (the same
    /// instance), every setting carried over, the Extra-only one the session kept too; its
    /// automation lane stays and moves the Extra; one undo step, undone and redone; refused for
    /// an effect without an Extra.
    #[test]
    fn use_the_extra_version_is_one_step_and_keeps_the_lanes() {
        let mut h = crate::tests_app::Harness::new(true, true);
        h.frames(2);
        let tube = Effect::TubeCompressor { threshold: -24.0, ratio: 4.0, attack_ms: 5.0, release_ms: 80.0, makeup: 3.0, drive: Some(0.7) };
        if let Some(s) = h.app.session.as_mut() {
            s.tracks[0].rack = vec![EffectSlot::new(tube.clone()), EffectSlot::new(named("Amplify"))];
            s.selected_track = 0;
            let i = s.tracks[0].auto.param_mut("fx.0.threshold", "Threshold", "Tube-modeled Compressor", -60.0, 0.0);
            s.tracks[0].auto.params[i].env = vec![(0.0, -30.0), (1.0, -10.0)];
        }
        h.app.session_push("Set up the rack");
        h.app.rack_clip_tab = false;
        h.app.rack_selected = Some(0);
        let uid = h.app.session.as_ref().unwrap().tracks[0].rack[0].uid;
        let steps = h.app.session_hist_pos;
        h.run("rack.use_extra_version").expect("switches");
        let slot = h.app.session.as_ref().unwrap().tracks[0].rack[0].clone();
        assert_eq!(slot.effect, Effect::Extra(Box::new(tube.clone())), "every setting, the Drive too");
        assert_eq!(slot.uid, uid, "the same instance");
        assert_eq!(h.app.session_hist_pos, steps + 1, "one undo step");
        let lane = |h: &crate::tests_app::Harness| h.app.session.as_ref().unwrap().tracks[0].auto.params.iter().find(|p| p.key == "fx.0.threshold").map(|p| p.env.clone());
        assert_eq!(lane(&h), Some(vec![(0.0, -30.0), (1.0, -10.0)]), "its lane stays");
        let named_for = |h: &crate::tests_app::Harness| h.app.session.as_ref().unwrap().tracks[0].auto.params.iter().find(|p| p.key == "fx.0.threshold").map(|p| p.fx_name.clone());
        assert_eq!(named_for(&h).as_deref(), Some("Tube-modeled Compressor Classic"), "and names the Classic, so it plays");
        {
            let t = &h.app.session.as_ref().unwrap().tracks[0];
            assert_eq!(crate::lanes::lane_problem(t, t.auto.params.iter().find(|p| p.key == "fx.0.threshold").unwrap()), None);
        }
        let mut x = slot.effect.clone();
        assert!(x.set_auto_param("threshold", -12.0) && x.set_auto_param("drive", 0.2), "and moves the Extra's settings");
        assert!(h.run("rack.use_extra_version").is_err(), "an Extra has no Extra");
        h.app.rack_selected = Some(1);
        assert!(h.run("rack.use_extra_version").is_err(), "nor has the Amplify");
        h.app.rack_selected = Some(0);
        h.app.undo();
        assert_eq!(h.app.session.as_ref().unwrap().tracks[0].rack[0].effect, tube, "undone");
        assert_eq!(named_for(&h).as_deref(), Some("Tube-modeled Compressor"), "its lane too");
        assert_eq!(lane(&h), Some(vec![(0.0, -30.0), (1.0, -10.0)]));
        h.app.redo();
        assert_eq!(h.app.session.as_ref().unwrap().tracks[0].rack[0].effect, Effect::Extra(Box::new(tube)), "redone");
    }

    /// An Extra's latency is its 1.4.0 processor's, so playback and export line it up as they
    /// did; craft's effect reports its own.
    #[test]
    fn an_extra_reports_its_own_delay() {
        for (name, want) in [("FFT Filter Classic", 512 + 511), ("Automatic Click Remover Classic", CLICK_LOOK), ("Delay Classic", 0)] {
            let got = named(name).make(48_000.0).latency();
            assert_eq!(got, want, "{name}");
        }
        assert_eq!(named("Convolution Reverb Classic").make(48_000.0).latency() % CONV_BLOCK, 0);
        assert_ne!(named("FFT Filter").make(48_000.0).latency(), named("FFT Filter Classic").make(48_000.0).latency());
    }

    /// What 1.6.0 saved and said keeps working under the Classic names (1.7.0): the 1.6.0 names in
    /// scripts and the assistant's tools, the command ids saved shortcuts name, and a session
    /// with a Classic ("Extra" in the file, as 1.6.0 wrote it) and its lanes, which play again.
    #[test]
    fn what_1_6_0_saved_still_works() {
        assert_eq!(current_name("Reverb Extra").as_deref(), Some("Reverb Classic"));
        assert_eq!(current_name(" tube-modeled compressor extra ").as_deref(), Some("Tube-modeled Compressor Classic"));
        assert_eq!(current_name("Graphic Equalizer Extra (20 Bands)").as_deref(), Some("Graphic Equalizer Classic (20 Bands)"));
        assert!(current_name("Reverb").is_none() && current_name("Amplify Extra").is_none() && current_name("Extra").is_none());
        assert_eq!(crate::mcp::effect_named("Reverb Extra"), Some(named("Reverb Classic")));
        assert_eq!(crate::mcp::effect_named("reverb classic"), Some(named("Reverb Classic")));
        assert_eq!(crate::commands::find("effect.reverb_extra").map(|c| c.title), Some("Reverb Classic"));
        assert_eq!(command_effect("effect.reverb_extra"), Some(named("Reverb Classic")));
        assert_eq!(command_effect("effect.dynamics_extra"), Some(named("Dynamics Classic")));
        assert_eq!(crate::commands::find("rack.use_extra_version").map(|c| c.title), Some(SWITCH));
        // a session as 1.6.0 saved it: the effect stored as "Extra", its lane named "Reverb Extra"
        let dir = std::env::temp_dir().join(format!("audiocraft-v2names-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("from 1.6.0.acsession");
        let mut s = crate::session::Session::new("From 1.6.0", 48_000, 0);
        let i = s.add_track(true);
        s.tracks[i].rack = vec![EffectSlot::new(named("Reverb Classic"))];
        let k = s.tracks[i].auto.param_mut("fx.0.room", "Reverb Extra: Room Size", "Reverb Extra", 0.0, 1.0);
        s.tracks[i].auto.params[k].env = vec![(0.0, 0.2), (1.0, 0.9)];
        s.path = Some(file.clone());
        let mut h = crate::tests_app::Harness::new(false, true);
        h.app.session = Some(s);
        h.app.save_session(false);
        let text = std::fs::read_to_string(&file).expect("saved");
        assert!(text.contains("\"Extra\"") && text.contains("\"Reverb Extra\""), "(stored as 1.6.0 stored it)");
        let mut h = crate::tests_app::Harness::new(false, true);
        h.app.try_load_session(&file).expect("opens");
        let t = &h.app.session.as_ref().unwrap().tracks[i];
        assert_eq!(t.rack[0].effect.name(), "Reverb Classic");
        let lane = t.auto.params.iter().find(|p| p.key == "fx.0.room").expect("the lane");
        assert_eq!((lane.fx_name.as_str(), lane.label.as_str()), ("Reverb Classic", "Reverb Classic: Room Size"));
        assert_eq!(crate::lanes::lane_problem(t, lane), None, "it plays");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
