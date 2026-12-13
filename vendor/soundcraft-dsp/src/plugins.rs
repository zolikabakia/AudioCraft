//! The built-in plugins and their registry.

pub mod auto_pan;
pub mod drums;
pub mod dynamics;
pub mod eq;
pub mod harmonic;
pub mod modulation;
pub mod sampler;
pub mod strip;
pub mod synth;
pub mod utility;

use crate::{Plugin, PluginInfo};

/// Every built-in plugin, in menu order.
pub(crate) static REGISTRY: &[&PluginInfo] = &[
    &strip::STRIP_INFO,
    &auto_pan::AUTOPAN_INFO,
    &modulation::RING_INFO,
    &harmonic::LOFI_INFO,
    &harmonic::RECT_INFO,
    &harmonic::SUB_INFO,
    &utility::SHIFT_INFO,
    &utility::DC_INFO,
    &synth::SYNTH_INFO,
    &drums::DRUM_INFO,
    &sampler::SAMPLER_INFO,
];

/// Constructs an (unprepared) plugin by id.
pub(crate) fn instantiate(id: &str) -> Option<Box<dyn Plugin>> {
    Some(match id {
        "channel_strip" => Box::new(strip::ChannelStrip::new()),
        "auto_pan" => Box::new(auto_pan::AutoPan::new()),
        "ring_mod" => Box::new(modulation::RingMod::new()),
        "lofi" => Box::new(harmonic::LoFi::new()),
        "rectifier" => Box::new(harmonic::Rectifier::new()),
        "subharmonic" => Box::new(harmonic::SubHarmonic::new()),
        "time_shift" => Box::new(utility::TimeShift::new()),
        "dc_offset_removal" => Box::new(utility::DcRemoval::new()),
        "subtractive_synth" => Box::new(synth::SubtractiveSynth::new()),
        "drum_synth" => Box::new(drums::DrumSynth::new()),
        "sampler" => Box::new(sampler::Sampler::new()),
        _ => return None,
    })
}
