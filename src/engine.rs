//! Real-time playback and recording through the system audio devices.

use crate::audio::AudioData;
use crate::dsp::{Chain, EffectSlot, Ready, Want};
use crate::session::{ChainCache, Mix, render_mix, sample_at};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

pub enum Source {
    None,
    File(Arc<AudioData>),
    Mix(Arc<Mix>),
}

/// How far past the dragged playhead a scrub grain plays, in seconds.
const SCRUB_GRAIN: f64 = 0.06;

pub struct Shared {
    /// What plays. Replacing it never waits: a late block already holds the mix its
    /// workers read (`note_pool_block`, ISSUES #830, #838, #845).
    pub source: Source,
    pub playing: bool,
    pub pos: f64,
    pub end: f64,
    pub loop_start: f64,
    pub looping: bool,
    pub rack_slots: Vec<EffectSlot>,
    /// Goes up whenever `rack_slots` changes: the interface sends the file's rack again only
    /// when its own copy or this changed (REVIEW item 147).
    pub rack_gen: u64,
    rack: Chain,
    pub rack_in: f32,
    pub rack_out: f32,
    pub rack_mix: f32,
    /// The rack Mix's dry copy, kept between blocks.
    dry_buf: Vec<Vec<f32>>,
    pub rack_power: bool,
    pub rack_in_meter: [f32; 2],
    pub rack_out_meter: [f32; 2],
    pub preview: Option<Vec<EffectSlot>>,
    pub(crate) preview_chain: Option<(Vec<EffectSlot>, Chain)>,
    pub out_rate: u32,
    pub out_channels: usize,
    /// The device output channels the Master's Left and Right play on (Preferences > Audio
    /// Channel Mapping; 0-based).
    pub out_map: [usize; 2],
    /// Tracks sent straight to hardware outputs, one buffer per device channel (this block).
    pub direct_out: Vec<Vec<f32>>,
    /// Channels of the main output device; `out_channels` adds the extra devices' after them.
    pub main_out: usize,
    /// Extra output devices: each plays a run of the numbered outputs after the main device's.
    pub extra_out: Vec<ExtraOut>,
    /// Extra input devices: (first numbered input, channels), after the main device's inputs.
    pub extra_in: Vec<(usize, usize)>,
    /// Stop once past this time and quiet for half a second (Preferences > Playback >
    /// Stop playback at the end: the session's end, after effect tails die away).
    pub stop_after: Option<f64>,
    /// `end` is a fixed stop (a post-roll, a punch-in's end): a changed mix never moves it.
    pub hold_end: bool,
    quiet: usize,
    /// A file-browser preview. It has its own source and position: prelisting a file must
    /// never move the editor's playhead or replace its mix. Written by the UI thread, read
    /// and advanced by the audio callback under `shared`.
    pub files_preview: Option<FilePreview>,
    pub meter: [f32; 2],
    pub track_meters: Vec<[f32; 2]>,
    pub recording: bool,
    /// Output frames played while recording with the play position held (Multitrack's
    /// pre-roll for delay compensation): the take's first that many frames came before the
    /// timeline moved and are cut when it stops (REVIEW item 302).
    pub rec_wait: usize,
    pub rec: RecBuf,
    pub rec_rate: u32,
    /// The last take lost samples (the interface did not keep its chunk pool filled).
    pub rec_overrun: bool,
    /// Which take is recording (a pool helper of an earlier take ends when it changes).
    pub rec_take: u64,
    pub in_meter: [f32; 2],
    /// Peak of every input channel (decaying), measured whenever the input is open: armed
    /// tracks show these on their meters before and during recording.
    pub in_peaks: Vec<f32>,
    /// Channels of the open input device (0 when it is closed).
    pub in_channels: usize,
    /// Tracks whose input is heard through the output (the track's I button).
    pub monitors: Vec<Monitor>,
    /// Monitored input, every input channel of each frame in a row (`mon_stride` a frame).
    mon_ring: std::collections::VecDeque<f32>,
    /// Monitoring at another input rate than the output's: the two input frames the output
    /// is between, and how far between (REVIEW item 45).
    mon_cur: [f32; 64],
    mon_next: [f32; 64],
    mon_frac: f64,
    mon_stride: usize,
    pub master_gain: f32,
    pub error: Option<String>,
    /// While stopped: where the playhead is being dragged to. The engine plays short stretches
    /// of audio from its read position up to just past this point (scrubbing).
    pub scrub: Option<f64>,
    scrub_fresh: bool,
    /// The last output frames (for the phase meter and goniometer).
    pub scope: std::collections::VecDeque<[f32; 2]>,
    /// Audio processing load, percent of the time each output buffer lasts.
    pub dsp_load: f32,
    /// Blocks that went out silent because the track workers were late: not done by the block's
    /// deadline, or still on an earlier block (ISSUES #807, #821): dropouts, shown with the load.
    pub late_blocks: u64,
    /// Tracks whose render failed on the track workers (each plays silent until the mix changes;
    /// ISSUES #833): told by the interface, never by the audio thread.
    pub failed_tracks: u64,
    /// `sync_mix_chains` was kept from bringing the chains in line by late workers: the
    /// interface asks again each frame (ISSUES #832).
    mix_sync_owed: bool,
    /// A flush of the effects late workers kept off: done on a later frame (ISSUES #838).
    flush_owed: bool,
    cache: ChainCache,
    pub(crate) scratch: Vec<Vec<f32>>,
    tmp: Vec<Vec<f32>>,
    /// One part of a Multitrack block (`render_mix`'s output), kept between callbacks so the
    /// audio thread does not allocate it every block (REVIEW item 57).
    pub(crate) part: Vec<Vec<f32>>,
}

/// The file rack's input and output gain (dB), mix (0..1) and power.
pub type FileRackOpts = (f32, f32, f32, bool);

impl Shared {
    pub(crate) fn new() -> Self {
        Shared {
            source: Source::None,
            playing: false,
            pos: 0.0,
            end: 0.0,
            loop_start: 0.0,
            looping: false,
            rack_slots: vec![],
            rack_gen: 0,
            rack: Chain::default(),
            rack_in: 1.0,
            rack_out: 1.0,
            rack_mix: 1.0,
            dry_buf: vec![],
            rack_power: true,
            rack_in_meter: [0.0; 2],
            rack_out_meter: [0.0; 2],
            preview: None,
            preview_chain: None,
            out_rate: 48000,
            out_channels: 2,
            out_map: [0, 1],
            direct_out: vec![],
            main_out: 2,
            extra_out: vec![],
            extra_in: vec![],
            stop_after: None,
            hold_end: false,
            quiet: 0,
            files_preview: None,
            meter: [0.0; 2],
            track_meters: vec![],
            recording: false,
            rec: RecBuf::default(),
            rec_rate: 48000,
            rec_overrun: false,
            rec_take: 0,
            in_meter: [0.0; 2],
            in_peaks: vec![],
            in_channels: 0,
            rec_wait: 0,
            monitors: vec![],
            mon_ring: std::collections::VecDeque::with_capacity(16384),
            mon_cur: [0.0; 64],
            mon_next: [0.0; 64],
            mon_frac: 0.0,
            mon_stride: 2,
            master_gain: 1.0,
            error: None,
            scrub: None,
            scrub_fresh: true,
            scope: std::collections::VecDeque::with_capacity(SCOPE_LEN),
            dsp_load: 0.0,
            late_blocks: 0,
            failed_tracks: 0,
            mix_sync_owed: false,
            flush_owed: false,
            cache: ChainCache::live(),
            scratch: vec![],
            tmp: vec![],
            part: vec![],
        }
    }

    /// The playing chain of a rack: the file rack (`None`), a track's (`Some(Ok(index))`, the
    /// Master at `MASTER_INDEX`) or a clip's (`Some(Err(clip id))`). UI thread.
    pub fn live_chain(&mut self, which: Option<Result<usize, u64>>) -> Option<&mut Chain> {
        let Some(which) = which else {
            return Some(&mut self.rack);
        };
        // no worker may still be rendering the chain handed out: none while one is (ISSUES #821,
        // #838; the callers do without a chain)
        if !self.cache.free() {
            return None;
        }
        match which {
            Ok(crate::session::MASTER_INDEX) => Some(&mut self.cache.master.1),
            Ok(i) => self.cache.chains.get_mut(i).map(|c| &mut c.1),
            Err(id) => self.cache.clips.get_mut(&id).map(|c| &mut c.1),
        }
    }

    /// `set_rack_with`, every processor made here (tests).
    #[cfg(test)]
    pub fn set_rack(&mut self, slots: &[EffectSlot], in_db: f32, out_db: f32, mix: f32, power: bool) {
        self.set_rack_with(slots, (in_db, out_db, mix, power), &mut Ready::default());
    }

    /// Set the file effects rack: its slots, and its gains, mix and power (`set_rack_opts`), with
    /// the processors `Engine::ready_rack` built. UI thread only.
    pub fn set_rack_with(&mut self, slots: &[EffectSlot], opts: FileRackOpts, ready: &mut Ready) {
        ready.stopped = !self.playing;
        if !crate::dsp::same_instances(&self.rack_slots, slots) {
            self.rack.update_with(slots, self.out_rate as f32, ready);
            self.rack_slots = slots.to_vec();
            self.rack_gen += 1;
        }
        self.set_rack_opts(opts);
        self.prepare_chains();
    }

    /// The file rack's chain (for tests).
    #[cfg(test)]
    pub fn rack_chain(&mut self) -> &mut Chain {
        &mut self.rack
    }

    /// The file rack's and the dialog preview's effects made ready for the channels of the
    /// file playing (interface thread): its first block then sizes nothing (ISSUES.md #641).
    /// Called where a file becomes the source and where those chains change.
    pub fn prepare_chains(&mut self) {
        if let Source::File(d) = &self.source {
            let n = d.channels().max(1);
            self.rack.prepare(n);
            if let Some((_, c)) = self.preview_chain.as_mut() {
                c.prepare(n);
            }
        }
    }

    /// The file rack's gains, mix and power, its effects unchanged.
    pub fn set_rack_opts(&mut self, (in_db, out_db, mix, power): FileRackOpts) {
        self.rack_in = crate::audio::undb(in_db);
        self.rack_out = crate::audio::undb(out_db);
        self.rack_mix = mix;
        self.rack_power = power;
    }

    /// Drop every effect chain (and so every plug-in instance). UI thread, at shutdown.
    pub fn release_plugins(&mut self) {
        self.playing = false;
        self.rack = Chain::default();
        self.rack_slots.clear();
        self.rack_gen += 1;
        // the plug-in chains end here, before their modules' exits: never left for a late worker
        self.cache.settle_at_exit();
        self.cache = ChainCache::live();
        self.preview = None;
        self.preview_chain = None;
        self.source = Source::None;
        self.files_preview = None;
    }

    /// The effect a dialog previews (`None`: no preview), its processors made here when none are
    /// ready (`Engine::preview` makes them before the lock). UI thread only, as the racks are: a
    /// changed setting updates the running effect, so the preview follows every change while it
    /// plays.
    fn set_preview_with(&mut self, slots: Option<Vec<EffectSlot>>, ready: &mut Ready) {
        let rate = self.out_rate as f32;
        ready.stopped = !self.playing;
        match slots {
            None => {
                self.preview = None;
                self.preview_chain = None;
            }
            Some(p) => {
                match self.preview_chain.as_mut() {
                    Some((held, ch)) if *held != p => {
                        ch.update_with(&p, rate, ready);
                        *held = p.clone();
                    }
                    Some(_) => {}
                    None => self.preview_chain = Some((p.clone(), Chain::new_with(&p, rate, ready))),
                }
                self.preview = Some(p);
                self.prepare_chains();
            }
        }
    }

    /// For tests: `set_preview_with`, every processor made here.
    #[cfg(test)]
    pub fn set_preview(&mut self, slots: Option<Vec<EffectSlot>>) {
        self.set_preview_with(slots, &mut Ready::default());
    }

    /// Forget the built chains so the next sync rebuilds them (after the output rate changed).
    /// UI thread only.
    pub fn reset_chains(&mut self) {
        self.rack = Chain::default();
        self.rack_slots.clear();
        self.rack_gen += 1;
        self.cache = ChainCache::live();
        self.preview_chain = None;
    }

    /// Silence everything the effects still hold (tails of reverbs, delays...). Called when
    /// playback stops and when the playhead is moved while stopped, so the sound that was
    /// playing can't come back out at the new spot. UI thread only. The app flushes through
    /// `Engine::flush_effects`, outside the lock (REVIEW item 2); this in-place one is for tests.
    #[cfg(test)]
    pub fn flush_effects(&mut self) {
        self.rack.flush();
        self.cache.flush();
        self.preview_chain = None;
    }

    /// Forget every held level reading. Call when the source or playhead changes so a quiet
    /// file can never inherit an old peak, hold line or clip light from a previous take.
    pub fn reset_meters(&mut self) {
        self.meter = [0.0; 2];
        self.track_meters.clear();
        self.rack_in_meter = [0.0; 2];
        self.rack_out_meter = [0.0; 2];
        self.in_meter = [0.0; 2];
        self.scope.clear();
    }

    /// Every live chain's missing copies made (`Chain::top_up_copies`), and what late workers kept
    /// off done (interface thread, each playing frame; ISSUES #781, #832).
    pub fn top_up(&mut self, ready: &mut Ready) {
        self.rack.top_up_copies();
        self.cache.top_up_copies();
        self.catch_up_owed(ready);
    }

    /// What late track workers kept off, done once they finish: the mix held for them let go, a
    /// sync of the chains (with the processors of `ready`) and a flush of the effects (interface
    /// thread, each frame). Never waits for them (ISSUES #832, #838, #851).
    pub fn catch_up_owed(&mut self, ready: &mut Ready) {
        if !self.cache.free() {
            return;
        }
        if self.mix_sync_owed {
            self.sync_mix_chains_with(ready);
        }
        self.catch_up_flush();
    }

    /// The processors `catch_up_owed` will need: none while nothing is owed, None while the
    /// workers are still busy.
    fn owed_wants(&mut self) -> Option<Vec<Want>> {
        match &self.source {
            Source::Mix(m) if self.mix_sync_owed => {
                let m = m.clone();
                self.cache.wants(&m, self.out_rate as f32)
            }
            _ => Some(vec![]),
        }
    }

    /// The flush late track workers kept off (a seek or Play-from during a stall), made once they
    /// finish; until then playback waits, silent (ISSUES #847). Any thread: the interface's frame
    /// and the waker, which goes on while the window doesn't draw (ISSUES #852). Never before a
    /// sync that is owed too: what it lets go on would play the new place through the chains from
    /// before an edit (ISSUES #856, #965).
    fn catch_up_flush(&mut self) {
        if self.flush_owed && self.can_flush() {
            self.flush_owed = false;
            self.rack.flush();
            self.cache.flush();
            if let Source::Mix(mix) = &self.source {
                self.cache.start_lanes(mix, self.pos);
            }
        }
    }

    /// The effects can be flushed now: no worker plays them, and they are the session's.
    fn can_flush(&mut self) -> bool {
        self.cache.free() && !self.mix_sync_owed
    }

    /// For tests: a flush is still owed (see `catch_up_owed`).
    #[cfg(test)]
    pub fn flush_owed(&self) -> bool {
        self.flush_owed
    }

    /// For tests: a sync is still owed (see `top_up`).
    #[cfg(test)]
    pub fn mix_sync_owed(&self) -> bool {
        self.mix_sync_owed
    }

    /// For tests: `sync_mix_chains_with`, every processor made here.
    #[cfg(test)]
    pub fn sync_mix_chains(&mut self) {
        self.sync_mix_chains_with(&mut Ready::default());
    }

    /// Bring the per-track chains in line with the multitrack snapshot, with the processors
    /// `Engine::ready_mix` built. Owed to a later frame when it could not tell which, as the
    /// workers were busy: they may have finished since, and what is missing would be built here,
    /// under the lock (ISSUES #956). UI thread only.
    pub fn sync_mix_chains_with(&mut self, ready: &mut Ready) {
        self.mix_sync_owed = ready.unknown;
        if ready.unknown {
            return;
        }
        ready.stopped = !self.playing;
        if let Source::Mix(m) = &self.source {
            let m = m.clone();
            let rate = self.out_rate as f32;
            self.mix_sync_owed = !self.cache.sync_with(&m, rate, ready);
        }
    }

    /// A block with nothing from the transport: the meters fall back, input monitoring goes on.
    fn idle_block(&mut self, n: usize) {
        self.meter = [self.meter[0] * 0.85, self.meter[1] * 0.85];
        for m in self.track_meters.iter_mut() {
            m[0] *= 0.85;
            m[1] *= 0.85;
        }
        self.mix_monitors(n);
    }

    /// After a block the track pool rendered (a pre-roll chunk too): its silent blocks and
    /// failed tracks counted, and the mix kept alive while its workers are still on it (let go
    /// once they finish, off the audio thread; ISSUES #821, #830, #841).
    fn note_pool_block(&mut self, m: &Arc<crate::session::Mix>) {
        self.late_blocks += self.cache.take_late() as u64;
        self.failed_tracks += self.cache.take_failed() as u64;
        if self.cache.workers_late() {
            self.cache.hold_mix(m);
        }
    }

    /// Render the file-browser preview independently of the main transport. A preview owns
    /// its own data and position; the editor's `source`, `pos` and playhead are never touched.
    /// Returns true while audio was produced (non-looping previews stop at their end).
    fn render_files_preview(&mut self, n: usize) -> bool {
        let Some(p) = self.files_preview.as_mut() else {
            return false;
        };
        let rate = self.out_rate.max(1);
        let dt = 1.0 / rate as f64;
        let frames = if p.looping {
            n
        } else {
            frames_left(p.end, p.pos, dt).min(n)
        };
        let chans = p.data.channels().max(1);
        p.tmp.resize(chans, vec![]);
        for c in p.tmp.iter_mut() {
            c.clear();
            c.resize(frames, 0.0);
        }
        let mut t = p.pos;
        for i in 0..frames {
            if p.looping && t >= p.end {
                t = 0.0;
            }
            for c in 0..chans {
                p.tmp[c][i] = crate::session::sample_at(&p.data, c, t);
            }
            t += dt;
        }
        p.pos = t;
        for (ch, out) in self.scratch.iter_mut().enumerate().take(2) {
            for (i, o) in out.iter_mut().enumerate().take(n) {
                let v = p.tmp[0].get(i).copied().unwrap_or(0.0);
                *o = if ch == 1 {
                    p.tmp[1.min(chans - 1)].get(i).copied().unwrap_or(v)
                } else {
                    v
                };
            }
        }
        // a short block is the last one: with under a sample left it rendered nothing, the
        // position never moved, and the preview played silence until stopped by hand
        if !p.looping && (p.pos >= p.end - dt * 0.5 || frames < n) {
            self.files_preview = None;
            // the last block counts whenever it held audio, also when it ended exactly on the
            // block's end (it was replaced by the normal render, usually silence)
            frames > 0
        } else {
            true
        }
    }

    /// For tests: the session's live chains.
    #[cfg(test)]
    pub(crate) fn cache_mut(&mut self) -> &mut ChainCache {
        &mut self.cache
    }

    /// Render `n` frames of output into self.scratch (2 channels), the device's lead unknown.
    pub(crate) fn render(&mut self, n: usize) {
        self.render_from(n, Instant::now(), None);
    }

    /// `render`, for the audio callback that began at `began`, whose device plays the block
    /// `lead` after the callback when the driver says: the track pool's deadline counts from the
    /// callback's start (the clock started after the engine's lock was had, which can take most
    /// of the buffer; ISSUES #823, #834), for the time the device has (#839).
    pub(crate) fn render_from(&mut self, n: usize, began: Instant, lead: Option<Duration>) {
        let rate = self.out_rate as f32;
        self.cache.block_start = Some(began);
        self.cache.block_time = crate::session::pool_budget(n, f64::from(self.out_rate.max(1)), lead);
        self.scratch.resize(2, vec![]);
        for c in self.scratch.iter_mut() {
            c.clear();
            c.resize(n, 0.0);
        }
        for c in self.direct_out.iter_mut() {
            c.clear();
            c.resize(n, 0.0);
        }
        // scrubbing: while stopped and the playhead is dragged, play from the read position
        // to a short grain past the pointer; jump when the pointer is far away or went back
        // A browser preview is independent: it has its own position and source, so the
        // editor's playhead, source and rack are left exactly as they were.
        if self.files_preview.is_some() && !self.playing {
            let mut sounded = self.render_files_preview(n);
            if self.scrub.is_some() {
                // if a scrub is still queued, it takes over once the preview ends; the block the
                // preview just rendered is not played again under the scrub
                sounded = false;
                self.files_preview = None;
                for c in self.scratch.iter_mut() {
                    c.fill(0.0);
                }
            }
            if sounded {
                // the editor's level meters are not the preview's: they fall back as when idle
                self.meter = [self.meter[0] * 0.85, self.meter[1] * 0.85];
                for c in 0..2 {
                    for s in &mut self.scratch[c] {
                        *s *= self.master_gain;
                    }
                }
                self.push_scope(n);
                // input monitoring goes on under a preview
                self.mix_monitors(n);
                return;
            }
        }
        // a flush late track workers kept off is still owed (a seek or Play-from during a stall):
        // the transport waits, silent, where it is until it is made, so nothing at the new place
        // plays through the old effects' tails (ISSUES #847); held time while recording
        if self.flush_owed {
            if self.playing && self.recording {
                self.rec_wait += n;
            }
            self.idle_block(n);
            return;
        }
        let mut scrub_end = None;
        if !self.playing {
            if let Some(target) = self.scrub {
                let len = match &self.source {
                    Source::File(d) => d.duration(),
                    Source::Mix(m) => m.length,
                    Source::None => 0.0,
                };
                let target = target.clamp(0.0, len.max(0.0));
                if target < self.pos - SCRUB_GRAIN - 0.005 || target > self.pos + 0.3 {
                    self.pos = if target > self.pos {
                        (target - 0.05).max(0.0)
                    } else {
                        target
                    };
                    self.scrub_fresh = true;
                    // a jump: the delayed effects are fed the audio before the new place again
                    // (REVIEW item 46), from the start of it: a jump mid pre-roll fed only its
                    // tail (item 296)
                    self.cache.reprime();
                }
                let lim = (target + SCRUB_GRAIN).min(len);
                if self.pos < lim {
                    scrub_end = Some(lim);
                }
            }
            if scrub_end.is_none() {
                self.idle_block(n);
                return;
            }
        }
        let scrubbing = scrub_end.is_some();
        // a loop shorter than one sample, or reversed, is no loop: it held one sample on every
        // frame (a constant value at the speakers, ISSUES.md #372)
        let looping = self.looping && !scrubbing && self.end - self.loop_start >= 1.0 / (rate as f64).max(1.0);
        let end = scrub_end.unwrap_or(self.end);
        let dt = 1.0 / rate as f64;
        let mut frames = n;
        let remain = frames_left(end, self.pos, dt);
        if !looping && remain < frames {
            frames = remain;
        }
        match &self.source {
            Source::None => {}
            Source::File(d) => {
                let d = d.clone();
                let chs = d.channels().max(1);
                self.tmp.resize(chs, vec![]);
                for c in self.tmp.iter_mut() {
                    c.clear();
                    c.resize(n, 0.0);
                }
                let mut t = self.pos;
                for i in 0..frames {
                    if looping && t >= self.end {
                        t = self.loop_start;
                    }
                    for (c, tc) in self.tmp.iter_mut().enumerate().take(chs) {
                        tc[i] = sample_at(&d, c, t);
                    }
                    t += dt;
                }
                self.pos = t;
                // effects rack (its chain is built on the UI thread; here it only processes)
                let pk = |b: &[Vec<f32>]| -> [f32; 2] {
                    let a = b
                        .first()
                        .map(|c| c.iter().fold(0.0f32, |m, s| m.max(s.abs())))
                        .unwrap_or(0.0);
                    let z = b
                        .get(1)
                        .map(|c| c.iter().fold(0.0f32, |m, s| m.max(s.abs())))
                        .unwrap_or(a);
                    [a, z]
                };
                let inm = pk(&self.tmp);
                if self.rack_power
                    && (!self.rack.is_empty()
                        || (self.rack_in - 1.0).abs() > 1e-6
                        || (self.rack_out - 1.0).abs() > 1e-6)
                {
                    let mix = self.rack_mix.clamp(0.0, 1.0);
                    // the dry copy in a kept buffer (no copy made in the callback), held back by
                    // the rack's latency so the blend is in step (REVIEW item 47)
                    let blend = mix < 0.999;
                    if blend {
                        self.dry_buf.resize(self.tmp.len(), vec![]);
                        for (d, b) in self.dry_buf.iter_mut().zip(self.tmp.iter()) {
                            d.clear();
                            d.extend_from_slice(b);
                        }
                    }
                    for c in self.tmp.iter_mut() {
                        for s in c.iter_mut() {
                            *s *= self.rack_in;
                        }
                    }
                    self.rack.process(&mut self.tmp);
                    if blend {
                        self.rack.delay_dry(&mut self.dry_buf);
                    } else {
                        self.rack.dry_unfed();
                    }
                    for (ci, c) in self.tmp.iter_mut().enumerate() {
                        for (i, s) in c.iter_mut().enumerate() {
                            *s *= self.rack_out;
                            if blend {
                                let d = self.dry_buf.get(ci).and_then(|d| d.get(i)).copied().unwrap_or(0.0);
                                *s = d * (1.0 - mix) + *s * mix;
                            }
                        }
                    }
                }
                let outm = pk(&self.tmp);
                for k in 0..2 {
                    self.rack_in_meter[k] = inm[k].max(self.rack_in_meter[k] * 0.85);
                    self.rack_out_meter[k] = outm[k].max(self.rack_out_meter[k] * 0.85);
                }
                // the dialog's preview chain, built and updated on the UI thread (`set_preview`)
                if self.preview.is_some()
                    && let Some((_, ch)) = self.preview_chain.as_mut() {
                        ch.process(&mut self.tmp);
                    }
                for i in 0..n {
                    self.scratch[0][i] = self.tmp[0][i];
                    self.scratch[1][i] = self.tmp[1.min(chs - 1)][i];
                }
            }
            Source::Mix(m) => 'mix: {
                let m = m.clone();
                // tracks sent to an output pair the device lacks play through the Master
                self.cache.out_channels = self.out_channels;
                self.cache.loop_range = (looping && self.end > self.loop_start).then_some((self.loop_start, self.end));
                // from a new play position, the delayed effects first take the audio before it
                // a block's worth per callback (REVIEW item 25): until it is all fed the block
                // is silent and the position waits
                // scrubbing plays its grains at once: no pre-roll (with a 1 s plug-in it held
                // every grain silent; REVIEW item 296)
                if scrubbing {
                    self.cache.skip_preroll();
                } else if !self.cache.preroll_step(&m, rate, self.pos, &mut self.tmp, &mut self.track_meters, n.max(256)) {
                    self.note_pool_block(&m);
                    for c in self.scratch.iter_mut().chain(self.direct_out.iter_mut()) {
                        c.fill(0.0);
                    }
                    if self.recording {
                        self.rec_wait += n;
                    }
                    break 'mix;
                }
                // Render in two parts when looping wraps inside the block.
                let mut done = 0;
                let mut out = std::mem::take(&mut self.scratch);
                let mut part = std::mem::take(&mut self.part);
                while done < frames {
                    let mut len = frames - done;
                    if looping {
                        let to_end = ((self.end - self.pos) / dt).max(0.0) as usize;
                        if to_end == 0 {
                            // a loop shorter than a sample (or the wrong way round) would never
                            // move on: the rest of this block is silence (REVIEW item 20)
                            if (self.end - self.loop_start) / dt < 1.0 {
                                for c in out.iter_mut() {
                                    for v in c.iter_mut().take(frames).skip(done) {
                                        *v = 0.0;
                                    }
                                }
                                break;
                            }
                            self.pos = self.loop_start;
                            continue;
                        }
                        len = len.min(to_end);
                    }
                    render_mix(
                        &m,
                        &mut self.cache,
                        rate,
                        self.pos,
                        len,
                        &mut part,
                        &mut self.tmp,
                        &mut self.track_meters,
                    );
                    self.note_pool_block(&m);
                    for c in 0..2 {
                        out[c][done..done + len].copy_from_slice(&part[c]);
                    }
                    // tracks sent straight to hardware outputs
                    let nd = self.cache.direct.len();
                    if self.direct_out.len() < nd {
                        self.direct_out.resize(nd, vec![0.0; n]);
                    }
                    for (c, d) in self.cache.direct.iter().enumerate() {
                        if let Some(o) = self.direct_out.get_mut(c) {
                            if o.len() < n {
                                o.resize(n, 0.0);
                            }
                            o[done..done + len].copy_from_slice(&d[..len.min(d.len())]);
                        }
                    }
                    self.pos += len as f64 * dt;
                    done += len;
                }
                self.scratch = out;
                self.part = part;
            }
        }
        if scrubbing {
            // short fades at both ends of a grain keep scrubbing free of clicks
            let fade = 96.min(frames);
            for c in self.scratch.iter_mut() {
                if self.scrub_fresh {
                    for (i, s) in c.iter_mut().take(fade).enumerate() {
                        *s *= i as f32 / fade as f32;
                    }
                }
                if frames < n {
                    for i in 0..fade {
                        c[frames - 1 - i] *= i as f32 / fade as f32;
                    }
                }
            }
            self.scrub_fresh = frames < n;
        } else {
            self.scrub_fresh = true;
            if !self.looping && frames < n {
                self.playing = false;
            }
        }
        for c in self.scratch.iter_mut() {
            for s in c.iter_mut() {
                *s *= self.master_gain;
            }
        }
        self.mix_monitors(n);
        for c in 0..2 {
            let pk = self.scratch[c].iter().fold(0.0f32, |m, s| m.max(s.abs()));
            self.meter[c] = pk.max(self.meter[c] * 0.85);
        }
        // past the session's end: stop when the tails have died away (half a second quiet)
        if let Some(end) = self.stop_after.filter(|_| self.playing && !self.looping) {
            if self.pos > end {
                let pk = self
                    .scratch
                    .iter()
                    .chain(self.direct_out.iter())
                    .flat_map(|c| c.iter())
                    .fold(0.0f32, |m, s| m.max(s.abs()));
                if pk < 1e-5 {
                    self.quiet += n;
                } else {
                    self.quiet = 0;
                }
                if self.quiet as f64 >= 0.5 * self.out_rate.max(1) as f64 {
                    self.playing = false;
                    self.quiet = 0;
                }
            } else {
                self.quiet = 0;
            }
        }
        self.push_scope(n);
    }

    /// The output's play run as a callback leaves it: the position while playing, None when
    /// stopped. Blocks missed after it are made up for only in that same run (`catch_up`).
    pub fn run_mark(&self) -> Option<f64> {
        self.playing.then_some(self.pos)
    }

    /// Make up for `frames` of output blocks given up on after `mark` (`run_mark`): only when
    /// the same run still plays from where it was. A hold while stopped, or while the interface
    /// set a new start or started playback, skipped the first frames of the next Play (and cut
    /// them from a take's start; ISSUES.md #350).
    pub fn catch_up(&mut self, frames: usize, mark: Option<f64>) {
        if mark.is_some_and(|p| self.playing && self.pos == p) {
            self.skip_frames(frames);
        }
    }

    /// Make up for `frames` of output given up on (REVIEW item 303): playing, the position
    /// moves on by them (round the loop when looping); held for the pre-roll while recording,
    /// they count as held time (item 302).
    pub fn skip_frames(&mut self, frames: usize) {
        if !self.playing || frames == 0 {
            return;
        }
        if matches!(self.source, Source::Mix(_)) && !self.cache.primed {
            if self.recording {
                self.rec_wait += frames;
            }
            return;
        }
        let mut p = self.pos + frames as f64 / self.out_rate.max(1) as f64;
        let len = self.end - self.loop_start;
        if self.looping && len > 0.0 && p >= self.end {
            p = self.loop_start + (p - self.loop_start) % len;
        }
        self.pos = p;
    }

    /// The block's last frames onto the scope: old ones leave first, so it never grows past
    /// the room it was made with (REVIEW item 188).
    fn push_scope(&mut self, n: usize) {
        let (Some(l), Some(r)) = (self.scratch.first(), self.scratch.get(1)) else {
            return;
        };
        let n = n.min(l.len()).min(r.len());
        let from = n.saturating_sub(SCOPE_LEN);
        while !self.scope.is_empty() && self.scope.len() + (n - from) > SCOPE_LEN {
            self.scope.pop_front();
        }
        for i in from..n {
            self.scope.push_back([l[i], r[i]]);
        }
    }

    /// Input values waiting on the monitor ring, and its room (for tests).
    #[cfg(test)]
    pub fn monitor_waiting(&self) -> usize {
        self.mon_ring.len()
    }
    #[cfg(test)]
    pub fn monitor_room(&self) -> usize {
        self.mon_ring.capacity()
    }

    /// Set the monitored tracks (interface thread). The monitor ring gets its full room here,
    /// so the input callback never grows it (REVIEW item 188).
    pub fn set_monitors(&mut self, monitors: Vec<Monitor>) {
        if !monitors.is_empty() {
            self.reserve_monitor();
        }
        self.monitors = monitors;
    }

    /// Room in the monitor ring for `MON_FRAMES` frames of every input channel (interface
    /// thread: where monitoring is set and where the input opens; REVIEW items 188, 293).
    pub fn reserve_monitor(&mut self) {
        let room = MON_FRAMES * self.in_channels.clamp(1, 64) + 64;
        self.mon_ring.reserve(room.saturating_sub(self.mon_ring.len()));
    }

    /// One input frame onto the monitor ring (input callback): the oldest frames leave first
    /// once it holds `MON_FRAMES`, so it stays bounded when no output takes from it (REVIEW 18).
    pub(crate) fn push_monitor(&mut self, frame: &[f32]) {
        let stride = frame.len().clamp(1, 64);
        self.mon_stride = stride;
        let cap = MON_FRAMES * stride;
        while self.mon_ring.len() + stride > cap && !self.mon_ring.is_empty() {
            for _ in 0..stride {
                self.mon_ring.pop_front();
            }
        }
        for c in 0..stride {
            self.mon_ring.push_back(frame.get(c).copied().unwrap_or(0.0));
        }
    }
}

/// Frames of stereo the level scope keeps.
pub const SCOPE_LEN: usize = 2048;

/// Most input frames the monitor ring holds (about 170 ms at 48 kHz).
pub const MON_FRAMES: usize = 8192;

/// The frames left from `pos` to `end` at `dt` seconds a frame, a part frame counted whole (a
/// hair of rounding error is not a frame). Rounded down, under one sample left gave 0 frames
/// forever: the position never reached the end and playback never stopped.
pub fn frames_left(end: f64, pos: f64, dt: f64) -> usize {
    if dt <= 0.0 || end.partial_cmp(&pos) != Some(std::cmp::Ordering::Greater) {
        return 0;
    }
    ((end - pos) / dt - 1e-6).max(0.0).ceil() as usize
}

/// An independent player for the Files panel. It plays a file from the browser without
/// touching the editor's playhead, source, rack or level meters.
pub struct FilePreview {
    pub data: Arc<AudioData>,
    pub pos: f64,
    pub end: f64,
    pub looping: bool,
    tmp: Vec<Vec<f32>>,
}

impl FilePreview {
    pub fn new(data: Arc<AudioData>, looping: bool) -> Self {
        Self {
            end: data.duration(),
            data,
            pos: 0.0,
            looping,
            tmp: vec![],
        }
    }
}

/// One monitored track: which input channels it hears, at what level and pan.
#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    /// Input channel for the left side and for the right side (the same one for mono).
    pub chans: [usize; 2],
    pub gain: f32,
    pub pan: f32,
}

impl Shared {
    /// Add the monitored input into the output buffer (input monitoring). The ring is kept
    /// short so what you hear is no more than a few buffers behind what you play.
    fn mix_monitors(&mut self, n: usize) {
        if self.monitors.is_empty() {
            self.mon_ring.clear();
            return;
        }
        let stride = self.mon_stride.clamp(1, 64);
        // the input runs at its own rate: its frames are read at that pace (linear between two),
        // so a 44.1 kHz microphone heard through a 48 kHz output is neither pitched up nor
        // broken up (REVIEW item 45)
        let step = if self.rec_rate > 0 && self.out_rate > 0 { self.rec_rate as f64 / self.out_rate as f64 } else { 1.0 };
        let keep = ((n as f64 * step) as usize * 3 + 256) * stride;
        while self.mon_ring.len() > keep {
            for _ in 0..stride {
                self.mon_ring.pop_front();
            }
        }
        for i in 0..n {
            // move on by the rate's step, taking the next input frames as they are passed
            self.mon_frac += step;
            let mut dry = false;
            while self.mon_frac >= 1.0 {
                if self.mon_ring.len() < stride {
                    dry = true;
                    break;
                }
                self.mon_frac -= 1.0;
                self.mon_cur = self.mon_next;
                for v in self.mon_next.iter_mut().take(stride) {
                    *v = self.mon_ring.pop_front().unwrap_or(0.0);
                }
            }
            if dry {
                self.mon_frac = self.mon_frac.min(1.0);
                break;
            }
            let t = self.mon_frac as f32;
            let mut f = [0.0f32; 64];
            for (c, v) in f.iter_mut().enumerate().take(stride) {
                *v = self.mon_cur[c] * (1.0 - t) + self.mon_next[c] * t;
            }
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for m in &self.monitors {
                // only the main input device's channels are monitored (an extra device's
                // run on their own clock); others are silent, never a wrong channel
                let pick = |c: usize| if c < stride { f[c] } else { 0.0 };
                let (a, b) = (pick(m.chans[0]), pick(m.chans[1]));
                let pan = m.pan.clamp(-1.0, 1.0);
                l += a * m.gain * (1.0 - pan.max(0.0));
                r += b * m.gain * (1.0 + pan.min(0.0));
            }
            if let Some(s) = self.scratch.get_mut(0).and_then(|c| c.get_mut(i)) {
                *s += l;
            }
            if let Some(s) = self.scratch.get_mut(1).and_then(|c| c.get_mut(i)) {
                *s += r;
            }
        }
    }
}

pub struct Engine {
    pub shared: Arc<Mutex<Shared>>,
    out_stream: Option<cpal::Stream>,
    in_stream: Option<cpal::Stream>,
    pub out_device_name: String,
    pub in_device_name: String,
    pub out_choice: Option<String>,
    pub in_choice: Option<String>,
    pub ctx: Option<egui::Context>,
    /// Set by the audio callbacks when the window should redraw: they never take egui's lock
    /// themselves (it is held for a whole frame's drawing; REVIEW item 49). `start_waker`'s
    /// thread passes it on.
    wake: Arc<AtomicBool>,
    /// Set by a stream's error callback when its device is gone (unplugged, the system's audio
    /// restarted): the interface reopens it and says so (REVIEW item 42).
    lost: Arc<DeviceWatch>,
    /// The same for the inputs (the main one and the extra ones): an input lost never stops
    /// playback or reopens the output (REVIEW item 297).
    lost_in: Arc<DeviceWatch>,
    /// How long the main output's last block lasted (microseconds), set by its callback: an
    /// input block waits at least that long for the lock the render holds (ISSUES #340).
    out_block_us: Arc<AtomicU64>,
    /// The stress test drives the output with a simulated device: no sound card is opened
    /// (`simulate_output`).
    simulated: bool,
    /// The output opened at another sample rate than before: every effect chain was rebuilt for
    /// it and the mix must follow (REVIEW item 43). Taken by the interface.
    pub rate_changed: bool,
    in_failed: bool,
    /// Channels of the input device, learned once (0: not yet).
    pub in_known: usize,
    /// The background question to the input device about its channel count (see
    /// `probe_input_channels`): its answer arrives here.
    in_probe: Option<std::sync::mpsc::Receiver<usize>>,
    /// Input probes that ended without an answer (`note_probe_failed`).
    probe_tries: u8,
    /// More output devices whose channels follow the main device's (Out 3/4 and on).
    pub extra_outs: Vec<String>,
    /// More input devices whose channels follow the main input's.
    pub extra_ins: Vec<String>,
    extra_out_streams: Vec<cpal::Stream>,
    extra_in_streams: Vec<cpal::Stream>,
    /// Extra output devices that could not be opened, and why; cleared when the outputs reopen.
    pub extra_out_note: Vec<String>,
    /// Extra input devices that could not be opened, and why; cleared when the inputs reopen
    /// (one list for both repeated the input notes and lost them on an output restart; REVIEW
    /// item 59).
    pub extra_in_note: Vec<String>,
}

/// The most channels AudioCraft plays or records at once.
pub const MAX_CHANNELS: usize = 64;

/// A side's (outputs' or inputs') device-lost flag. Streams are numbered by when they were
/// opened: an error from a stream already replaced is not counted (REVIEW item 297).
#[derive(Default)]
pub struct DeviceWatch {
    lost: AtomicBool,
    era: AtomicU64,
}

impl DeviceWatch {
    /// The number of the streams opened now.
    pub fn token(&self) -> u64 {
        self.era.load(Ordering::Relaxed)
    }
    /// A stream of number `era` lost its device (counted only if it is still the current one).
    pub fn report(&self, era: u64) {
        if era == self.token() {
            self.lost.store(true, Ordering::Relaxed);
        }
    }
    /// New streams take over: the old ones' errors no longer count.
    pub fn renew(&self) {
        self.era.fetch_add(1, Ordering::Relaxed);
        self.lost.store(false, Ordering::Relaxed);
    }
    /// Whether a device was lost (and forget it).
    pub fn take(&self) -> bool {
        self.lost.swap(false, Ordering::Relaxed)
    }
}

/// Whether a stream error means its device is gone and the stream must be opened again.
fn device_gone(e: &cpal::Error) -> bool {
    matches!(
        e.kind(),
        cpal::ErrorKind::DeviceNotAvailable | cpal::ErrorKind::StreamInvalidated | cpal::ErrorKind::HostUnavailable
    )
}

/// Turn on flush-to-zero and denormals-are-zero for this thread's float maths (x86: MXCSR's FTZ
/// and DAZ bits; aarch64: FPCR's FZ bit): an effect tail fading below 1e-38 otherwise costs many
/// times more per sample on the audio thread, while the session is silent (ISSUES.md #489).
/// Cheap; the audio callbacks call it on every block.
pub fn flush_denormals_to_zero() {
    #[cfg(target_arch = "x86_64")]
    {
        #[allow(deprecated)]
        // SAFETY: reads and writes this thread's SSE control register; setting FTZ and DAZ only
        // changes how tiny results round, never memory
        unsafe {
            use std::arch::x86_64::{_mm_getcsr, _mm_setcsr};
            let c = _mm_getcsr();
            if c & 0x8040 != 0x8040 {
                _mm_setcsr(c | 0x8040);
            }
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: reads and writes this thread's floating-point control register's FZ bit
        unsafe {
            let mut fpcr: u64;
            std::arch::asm!("mrs {}, fpcr", out(reg) fpcr);
            if fpcr & (1 << 24) == 0 {
                fpcr |= 1 << 24;
                std::arch::asm!("msr fpcr, {}", in(reg) fpcr);
            }
        }
    }
}

/// Whether this thread flushes denormals to zero (for tests).
#[cfg(test)]
pub fn flushes_denormals() -> bool {
    let tiny = std::hint::black_box(1e-38f32);
    std::hint::black_box(tiny * 0.01) == 0.0
}

/// How long an output block waits for the engine's lock: most of the block's own length, so a
/// short hold by the interface costs nothing, while a long one (effect tails flushed after
/// Stop) still leaves the sound card a faded block in time (REVIEW items 2, 303).
pub(crate) fn block_wait(frames: usize, rate: f64) -> Duration {
    Duration::from_secs_f64(frames as f64 / rate.max(1.0) * 0.75)
}

/// How long an input block of `frames` waits for the engine's lock: as long as an output block
/// would (`block_wait`), and at least one main output block's length (`out_block_us`, at most
/// 200 ms), since the output callback holds the lock for its whole render, plug-ins included:
/// at a high DSP load a short input block gave up on the audio thread's own hold and real
/// input became silence (ISSUES #340). The interface's long holds are still given up on.
pub(crate) fn input_wait(frames: usize, rate: f64, out_block_us: u64) -> Duration {
    let render = Duration::from_micros(out_block_us.min(200_000)).mul_f64(1.1);
    block_wait(frames, rate).max(render)
}

/// The main output device's callback: each block rendered from the engine (its lock waited for
/// briefly, else a fade from the last frame), mapped onto the device's `chans` channels at
/// `rate` Hz. Made here so a test can run it with a callback's info of its own.
pub(crate) fn output_callback<T>(
    shared: Arc<Mutex<Shared>>,
    chans: usize,
    rate: f64,
    out_block: Arc<AtomicU64>,
    wake: Arc<AtomicBool>,
) -> impl FnMut(&mut [T], &cpal::OutputCallbackInfo) + Send + 'static
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    // the last frame played, per channel: what a missed block fades out from
    let mut tail = [0.0f32; MAX_CHANNELS];
    // frames of blocks given up on (the lock not had in time), not yet made up for, and the
    // play run they belong to (`Shared::run_mark` after the last block rendered)
    let mut missed = 0usize;
    let mut run: Option<f64> = None;
    move |data: &mut [T], info: &cpal::OutputCallbackInfo| {
        // the block's deadlines count from here (ISSUES #834)
        let began = Instant::now();
        flush_denormals_to_zero();
        let frames = data.len() / chans.max(1);
        out_block.store((frames as f64 / rate * 1e6) as u64, Ordering::Relaxed);
        // the engine's lock, waited for three quarters of this buffer at most
        // (`block_wait`): a short hold by the interface costs nothing, a long one
        // (effect tails flushed after Stop) never leaves the sound card without
        // samples. Then this block fades out from the last frame instead of
        // clicking (REVIEW items 2, 303, 315)
        let Some(mut s) = lock_within(&shared, block_wait(frames, rate)) else {
            fade_from_tail(data, chans, &mut tail);
            // the next block moves the position on by this one: playback keeps
            // time with the input, so a take is not shifted by the gap
            missed += frames;
            return;
        };
        if missed > 0 {
            s.catch_up(std::mem::take(&mut missed), run);
        }
        // timed from here: waiting for the lock (the interface flushing effect
        // tails after Stop, for example) is not audio work, and counting it showed
        // loads of thousands of percent
        let started = Instant::now();
        let was = s.playing || s.files_preview.is_some();
        s.render_from(frames, began, device_lead(info));
        run = s.run_mark();
        // DSP load, as audio programs show it: the share of the buffer's own
        // duration spent working it out (smoothed; peaks held briefly)
        let budget = frames as f64 / s.out_rate.max(1) as f64;
        if budget > 0.0 {
            let load = (started.elapsed().as_secs_f64() / budget * 100.0) as f32;
            s.dsp_load = if load > s.dsp_load {
                load
            } else {
                s.dsp_load * 0.97 + load * 0.03
            };
        }
        // the Master plays on its mapped channels (Preferences > Audio Channel
        // Mapping), tracks sent to a hardware pair on theirs
        // every numbered output: this device's first, then the extra devices'
        let total = out_total(s.out_channels, chans);
        let pick = |m: usize, fallback: usize| if m < total { m } else { fallback };
        let (ml, mr) = (pick(s.out_map[0], 0), pick(s.out_map[1], 1.min(total - 1)));
        let cap = extra_cap(s.out_rate);
        for (i, fr) in data.chunks_mut(chans).enumerate() {
            let l = s.scratch[0].get(i).copied().unwrap_or(0.0);
            let r = s.scratch[1].get(i).copied().unwrap_or(0.0);
            let mut frame = [0.0f32; MAX_CHANNELS];
            for (c, v) in frame.iter_mut().enumerate().take(total) {
                *v = s.direct_out.get(c).and_then(|d| d.get(i)).copied().unwrap_or(0.0);
                if total == 1 {
                    *v += 0.5 * (l + r);
                } else {
                    if c == ml {
                        *v += l;
                    }
                    if c == mr {
                        *v += r;
                    }
                }
            }
            // never a NaN or an infinite blast at the sound card, whatever a file or
            // a gain held (REVIEW item 48)
            for v in frame.iter_mut() {
                *v = safe_out(*v);
            }
            tail = frame;
            // a device with more channels than AudioCraft mixes (MADI, Dante): the
            // ones past MAX_CHANNELS stay silent
            for (c, smp) in fr.iter_mut().enumerate() {
                *smp = T::from_sample(frame.get(c).copied().unwrap_or(0.0));
            }
            for e in s.extra_out.iter_mut() {
                e.push(&frame[e.first.min(MAX_CHANNELS)..(e.first + e.chans).min(MAX_CHANNELS)], cap);
            }
        }
        if was {
            wake.store(true, Ordering::Relaxed);
        }
    }
}

/// How long after the callback the device plays the block it asks for, when the driver says
/// (ISSUES #839).
fn device_lead(info: &cpal::OutputCallbackInfo) -> Option<Duration> {
    let t = info.timestamp();
    t.playback.checked_duration_since(t.callback)
}

/// One step of the waker thread: a flush owed since a seek during a stall is made once the
/// workers finish, also while the window doesn't draw (minimized, a seek through MCP; it waited
/// for the next frame; ISSUES #852), unless a sync of the chains is owed too: only the
/// interface's frame makes that (it builds chains), then the flush. Never waits for the lock: a
/// busy one is tried again on the next step. True when an audio callback asked for a redraw.
pub(crate) fn waker_step(shared: &std::sync::Weak<Mutex<Shared>>, wake: &AtomicBool) -> bool {
    if let Some(shared) = shared.upgrade()
        && let Ok(mut s) = shared.try_lock()
    {
        s.catch_up_flush();
    }
    wake.swap(false, Ordering::Relaxed)
}

/// Frames of the fade an output block plays when the engine's lock was not had in time.
const MISS_FADE: usize = 64;

/// An output block whose engine lock was not had in time: it fades from the last frame played
/// (`tail`, then cleared) to silence over `MISS_FADE` frames instead of clicking (REVIEW items 2,
/// 303, 315); `chans` channels a frame. Nothing allocated.
fn fade_from_tail<T: cpal::SizedSample + cpal::FromSample<f32>>(data: &mut [T], chans: usize, tail: &mut [f32; MAX_CHANNELS]) {
    for (i, fr) in data.chunks_mut(chans.max(1)).enumerate() {
        let g = if i < MISS_FADE { 1.0 - i as f32 / MISS_FADE as f32 } else { 0.0 };
        for (c, smp) in fr.iter_mut().enumerate() {
            *smp = T::from_sample(tail.get(c).copied().unwrap_or(0.0) * g);
        }
    }
    *tail = [0.0; MAX_CHANNELS];
}

/// The engine's lock, waited for up to `limit`; None when it was not had in time.
pub(crate) fn lock_within(shared: &Mutex<Shared>, limit: Duration) -> Option<std::sync::MutexGuard<'_, Shared>> {
    let waited = Instant::now();
    loop {
        match shared.try_lock() {
            Ok(g) => return Some(g),
            Err(std::sync::TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) if waited.elapsed() < limit => std::thread::yield_now(),
            Err(std::sync::TryLockError::WouldBlock) => return None,
        }
    }
}

/// The engine's lock for an input block of `frames` frames on the take's channels
/// `first..first + chans`, waited for like an output block (`block_wait`). When it is not had
/// in time the block is counted in `owed` and given up on, so a long hold by the interface
/// never stalls the input device; the next block that gets the lock writes what is owed into
/// the take as silence, so the take keeps its timing and says it lost samples (REVIEW item 2).
/// Input frames given up on (the lock not had in time), and the take that was recording when
/// the input last had the lock (`RecBuf::id`; None when none was).
#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Owed {
    pub frames: usize,
    pub take: Option<u64>,
}

pub(crate) fn lock_for_input<'a, T>(
    shared: &'a Mutex<Shared>,
    data: &[T],
    chans: usize,
    rate: f64,
    first: usize,
    st: &mut InputState,
    out_block_us: u64,
) -> Option<std::sync::MutexGuard<'a, Shared>>
where
    T: cpal::SizedSample,
    f32: cpal::FromSample<T>,
{
    let frames = data.len() / chans.max(1);
    let arrived = Instant::now();
    let Some(mut s) = lock_within(shared, input_wait(frames, rate, out_block_us)) else {
        // kept for the next block that has the lock, in order; past the ring's room (or once
        // something was owed, so nothing jumps ahead of that silence) owed as silence. Another
        // device's callback holding the lock for a moment no longer costs a block (ISSUES #796)
        if st.owed.frames == 0 && st.held + data.len() <= st.ring.capacity() {
            for v in data {
                st.ring.push_back(<f32 as cpal::FromSample<T>>::from_sample_(*v));
            }
            st.held += data.len();
        } else {
            st.owed.frames = st.owed.frames.saturating_add(frames);
        }
        return None;
    };
    // what was kept or missed goes into the take only if that take was already recording: blocks
    // missed with nothing recording (or into another take) never start a new take with
    // silence (ISSUES.md #367)
    let now = s.recording.then(|| s.rec.id());
    if now.is_some() && now == st.owed.take {
        let n = st.ring_chans.max(1);
        let mut c = 0usize;
        for v in st.ring.drain(..) {
            s.rec.push(first + c, v);
            c = (c + 1) % n;
        }
        if st.owed.frames > 0 {
            s.rec.owe(first, chans, st.owed.frames);
        }
    }
    st.ring.clear();
    st.held = 0;
    st.owed.frames = 0;
    st.owed.take = now;
    // the device's count once this block is in, against the time the block came: its clock
    // (ISSUES #797)
    if now.is_some() {
        let after = s.rec.len_of(first) + frames;
        s.rec.note_block(first, arrived, after, rate);
    }
    Some(s)
}

/// One input device's callback state: the blocks it could not hand to the take yet (the engine's
/// lock not had in time: another device's callback, the render or the interface held it), kept
/// in order in a ring made with the stream, and what found no room there (owed as silence).
pub(crate) struct InputState {
    pub owed: Owed,
    ring: std::collections::VecDeque<f32>,
    /// Samples in the ring (never past its capacity, so a push never allocates).
    held: usize,
    ring_chans: usize,
}

impl InputState {
    /// The most memory a device's ring holds (16 MB: a third of a second of 64 channels at 192
    /// kHz, seconds of a stereo input).
    pub const RING_BYTES: usize = 16 << 20;

    /// The state for a device of `chans` channels at `rate`: room for half a second, at most
    /// `RING_BYTES`. Made where the stream is built, never in its callback.
    pub fn new(chans: usize, rate: f64) -> InputState {
        let chans = chans.max(1);
        let half = (rate.max(1.0) * 0.5) as usize * chans;
        InputState::with_room(chans, half.min(InputState::RING_BYTES / 4) / chans)
    }

    /// How many frames the ring keeps.
    pub fn room_frames(&self) -> usize {
        self.ring.capacity() / self.ring_chans.max(1)
    }

    /// A state whose ring holds `frames` frames (the tests make small ones).
    pub fn with_room(chans: usize, frames: usize) -> InputState {
        let chans = chans.max(1);
        InputState { owed: Owed::default(), ring: std::collections::VecDeque::with_capacity(frames * chans), held: 0, ring_chans: chans }
    }
}

/// The channel count a device stream is split by: never 0, since a driver reporting no
/// channels made `chunks_exact(0)` panic the audio thread (REVIEW item 60).
pub(crate) fn device_channels(n: u16) -> usize {
    usize::from(n).max(1)
}

/// Most frames waiting for an extra output device: a quarter second, at least 1024.
pub fn extra_cap(rate: u32) -> usize {
    (rate as usize / 4).max(1024)
}

/// A sample as it may reach a sound card: silence for a NaN or an infinity, and never past
/// +-4 (a hard safety limit far above full scale; REVIEW item 48).
pub fn safe_out(v: f32) -> f32 {
    if v.is_finite() { v.clamp(-4.0, 4.0) } else { 0.0 }
}

/// An extra output device's callback: the engine's lock waited for as long as the main
/// output's (ISSUES.md #368); a block not had in time fades out from its last frame instead of
/// clicking, and the next block drops what it would have played, so the device stays in step
/// with the main one instead of falling a block further behind each time (ISSUES.md #591).
pub struct ExtraPlayer {
    k: usize,
    chans: usize,
    rate: f64,
    /// The last frame played, per channel: what a missed block fades out from.
    tail: [f32; MAX_CHANNELS],
    /// Frames of blocks given up on, still to drop from the ring.
    missed: usize,
}

impl ExtraPlayer {
    pub fn new(k: usize, chans: usize, rate: f64) -> ExtraPlayer {
        ExtraPlayer { k, chans: chans.max(1), rate, tail: [0.0; MAX_CHANNELS], missed: 0 }
    }

    /// Fill one block of the device's interleaved buffer.
    pub fn block<T: cpal::SizedSample + cpal::FromSample<f32>>(&mut self, shared: &Mutex<Shared>, data: &mut [T]) {
        let chans = self.chans;
        let frames = data.len() / chans;
        let Some(mut s) = lock_within(shared, block_wait(frames, self.rate)) else {
            fade_from_tail(data, chans, &mut self.tail);
            self.missed = self.missed.saturating_add(frames);
            return;
        };
        match s.extra_out.get_mut(self.k).filter(|e| e.chans == chans) {
            Some(e) => {
                if self.missed > 0 {
                    e.skip(std::mem::take(&mut self.missed));
                }
                let n = chans.min(MAX_CHANNELS);
                let mut fr32 = [0.0f32; MAX_CHANNELS];
                for fr in data.chunks_mut(chans) {
                    let m = fr.len().min(n);
                    e.pop_into(&mut fr32[..m]);
                    for (o, v) in fr.iter_mut().zip(&fr32[..m]) {
                        *o = T::from_sample(*v);
                    }
                    for o in fr.iter_mut().skip(m) {
                        *o = T::from_sample(0.0f32);
                    }
                    self.tail[..m].copy_from_slice(&fr32[..m]);
                }
            }
            None => {
                data.iter_mut().for_each(|v| *v = T::from_sample(0.0f32));
                self.tail = [0.0; MAX_CHANNELS];
                self.missed = 0;
            }
        }
    }
}

/// The ring between the main output's callback and an extra output device's: the main device
/// writes each frame's numbered outputs `first..first + chans`, the extra device plays them.
pub struct ExtraOut {
    pub first: usize,
    pub chans: usize,
    ring: std::collections::VecDeque<f32>,
    /// Playing (the ring had filled once); silent again after it ran dry, until it refills.
    primed: bool,
}

impl ExtraOut {
    /// `rate`: the main output's; the ring is made at once with room for the most frames that
    /// may wait (`extra_cap`), so the output callback never grows it (REVIEW item 188).
    pub fn new(first: usize, chans: usize, rate: u32) -> ExtraOut {
        let chans = chans.max(1);
        let ring = std::collections::VecDeque::with_capacity(extra_cap(rate) * chans + chans);
        ExtraOut { first, chans, ring, primed: false }
    }

    /// One frame from the main device (missing channels silent); at most `cap` frames wait,
    /// the oldest leaving before the new one comes in.
    pub fn push(&mut self, frame: &[f32], cap: usize) {
        while !self.ring.is_empty() && self.ring.len() + self.chans > cap.max(1) * self.chans {
            self.ring.drain(..self.chans.min(self.ring.len()));
        }
        for c in 0..self.chans {
            self.ring.push_back(frame.get(c).copied().unwrap_or(0.0));
        }
    }

    /// One frame for the extra device: whole frames only, silence until a few buffers wait (two
    /// devices' callbacks never line up), and while the ring is dry.
    pub fn pop_into<T: cpal::SizedSample + cpal::FromSample<f32>>(&mut self, out: &mut [T]) {
        let need = self.chans;
        if !self.primed && self.ring.len() >= need * 1024 {
            self.primed = true;
        }
        if self.primed && self.ring.len() >= need {
            for (c, v) in out.iter_mut().enumerate() {
                *v = T::from_sample(if c < need { self.ring.pop_front().unwrap_or(0.0) } else { 0.0 });
            }
            // a channel count the device has beyond the ring's (never, but safe)
            for _ in out.len()..need {
                self.ring.pop_front();
            }
        } else {
            self.primed = false;
            out.iter_mut().for_each(|v| *v = T::from_sample(0.0f32));
        }
    }

    /// Drop up to `frames` whole frames from the front: what a block the extra device gave up
    /// on would have played, so it stays in step with the main device (ISSUES.md #591).
    pub fn skip(&mut self, frames: usize) {
        let n = frames.min(self.ring.len() / self.chans.max(1)) * self.chans;
        self.ring.drain(..n);
    }

    /// Room in the ring (for tests: it never grows).
    #[cfg(test)]
    pub fn room(&self) -> usize {
        self.ring.capacity()
    }

    /// Frames waiting (for tests).
    #[cfg(test)]
    pub fn waiting(&self) -> usize {
        self.ring.len() / self.chans
    }
}

/// The numbered outputs the output callback mixes: every channel of the device (`chans`) and
/// of the extra devices (`out_channels`), at most `MAX_CHANNELS`, at least one. A device whose
/// default format has more than `MAX_CHANNELS` channels made `clamp` panic on the audio thread.
pub fn out_total(out_channels: usize, chans: usize) -> usize {
    out_channels.max(chans).clamp(1, MAX_CHANNELS)
}

/// A sample format the input and output callbacks read and write.
fn usable_format(f: cpal::SampleFormat) -> bool {
    matches!(f, cpal::SampleFormat::F32 | cpal::SampleFormat::I16 | cpal::SampleFormat::U16 | cpal::SampleFormat::I32 | cpal::SampleFormat::F64)
}

/// A device format that runs at `rate`, in a sample format the callbacks take and with no more
/// channels than they handle.
fn usable_at(r: &cpal::SupportedStreamConfigRange, rate: u32) -> bool {
    r.min_sample_rate() <= rate && rate <= r.max_sample_rate() && usable_format(r.sample_format()) && (r.channels() as usize) <= MAX_CHANNELS
}

/// The device format with the most channels at the default format's rate. Windows' shared mode
/// lists only the system's mix format; other systems list every layout a multichannel interface
/// has. The default format wins ties, and among the rest the default's sample type comes first.
pub fn widest(default: cpal::SupportedStreamConfig, ranges: impl IntoIterator<Item = cpal::SupportedStreamConfigRange>) -> cpal::SupportedStreamConfig {
    let rate = default.sample_rate();
    let fmt = default.sample_format();
    let best = ranges
        .into_iter()
        .filter(|r| usable_at(r, rate))
        .filter(|r| r.channels() > default.channels())
        .max_by_key(|r| (r.channels(), r.sample_format() == fmt));
    match best {
        Some(r) => r.with_sample_rate(rate),
        None => default,
    }
}

/// The format with the most channels that runs at `rate` (an extra device must match the main
/// device's rate), or none.
pub fn at_rate(ranges: impl IntoIterator<Item = cpal::SupportedStreamConfigRange>, rate: u32) -> Option<cpal::SupportedStreamConfig> {
    ranges
        .into_iter()
        .filter(|r| usable_at(r, rate))
        .max_by_key(|r| (r.channels(), r.sample_format() == cpal::SampleFormat::F32))
        .map(|r| r.with_sample_rate(rate))
}

/// Samples per chunk of a take (about 1.4 s of one channel at 48 kHz).
pub const REC_CHUNK: usize = 1 << 16;

/// A recording take that the input callbacks fill without ever allocating (REVIEW items 1,
/// 182, 189, 258). Each channel is a list of fixed-size chunks; a full chunk is followed by one
/// taken from a pool kept filled by a helper thread (`Engine::start_recording` starts it; it
/// runs whether or not the window draws, so a minimized or busy window never starves it), and
/// by the interface too. The chunk lists keep spare capacity, so a push never grows a `Vec` in
/// the callback, and new chunks have every page touched before they are handed in (no page
/// faults in the callback). If the pool still runs dry, the samples that could not be stored are
/// counted per channel and written as silence as soon as a chunk is there (and at the end), so
/// the take keeps its length and its channels stay aligned; `overrun` says it happened.
#[derive(Default)]
pub struct RecBuf {
    /// This take's identity in the running app (0 for none): what the input callbacks owe
    /// missed frames to (see `Owed`).
    id: u64,
    chans: Vec<RecChannel>,
    pool: Vec<Box<[f32]>>,
    /// Chunks the pool should hold per channel (about `AHEAD_SECS` of audio).
    ahead: usize,
    /// Samples were lost (written as silence) because no chunk was ready.
    pub overrun: bool,
    /// Each input device's frame count against the time its blocks arrived, fitted as they
    /// come (made beforehand, never grown here): how fast each extra device's clock ran against
    /// the main one's (`follow_clocks`, ISSUES #797).
    fits: Vec<ClockFit>,
    /// When the take began (the fits' time zero).
    t0: Option<Instant>,
}

/// The most input devices whose clocks a take follows.
const MAX_FITS: usize = 32;

/// One input device's frame count `y` (the first of its channels, missed frames included)
/// against the time `t` its block arrived (seconds from the take's start), fitted by least
/// squares as the blocks come (Welford's sums: no list kept, nothing allocated). A block can
/// arrive late (the system was busy) but never early, so of each `FIT_WINDOW` of blocks only the
/// least late one goes into the fit: a burst of late blocks (a thread starting, a busy moment)
/// leaned a fit of every block 2 ppm off. Counts sampled at another device's blocks drift
/// against its block grid instead (ISSUES #797: 6-11 ppm off over 10 s).
#[derive(Clone, Copy, Debug, Default)]
pub struct ClockFit {
    pub first: usize,
    /// The window being looked at: its first count and its least late block (t, y, lateness).
    win_from: f64,
    best: Option<(f64, f64, f64)>,
    n: f64,
    mt: f64,
    my: f64,
    ctt: f64,
    cty: f64,
    cyy: f64,
}

/// Seconds of blocks of which the least late one is fitted (see `ClockFit`).
const FIT_WINDOW: f64 = 0.1;

impl ClockFit {
    /// A block arrived at `t` leaving the count at `y`, on a device of `rate` frames a second.
    fn block(&mut self, t: f64, y: f64, rate: f64) {
        let late = t - y / rate.max(1.0);
        if self.best.is_none_or(|b| late < b.2) {
            self.best = Some((t, y, late));
        }
        if y - self.win_from >= FIT_WINDOW * rate
            && let Some((bt, by, _)) = self.best.take()
        {
            self.add(bt, by);
            self.win_from = y;
        }
    }

    fn add(&mut self, t: f64, y: f64) {
        self.n += 1.0;
        let dt = t - self.mt;
        let dy = y - self.my;
        self.mt += dt / self.n;
        self.my += dy / self.n;
        self.ctt += dt * (t - self.mt);
        self.cty += dt * (y - self.my);
        self.cyy += dy * (y - self.my);
    }

    /// Frames a second and the standard error of that, once six windows are in.
    pub fn rate(&self) -> Option<(f64, f64)> {
        if self.n < 6.0 || self.ctt <= 0.0 {
            return None;
        }
        let b = self.cty / self.ctt;
        let rss = (self.cyy - b * self.cty).max(0.0);
        Some((b, (rss / (self.n - 2.0) / self.ctt).sqrt()))
    }
}

#[derive(Default)]
struct RecChannel {
    chunks: Vec<Box<[f32]>>,
    /// How much of the last chunk is filled.
    fill: usize,
    /// Samples that found no room, still to be written as silence.
    missed: usize,
}

impl RecBuf {
    /// Seconds of audio the pool keeps ready per channel (at most `POOL_BYTES` in all).
    pub const AHEAD_SECS: usize = 20;
    /// The most memory the pool holds ready, all channels together (REVIEW item 269: 20 s of
    /// 64 channels at 192 kHz was close to 1 GB).
    pub const POOL_BYTES: usize = 192 << 20;

    /// Chunks the pool keeps ready per channel for a take of `n` channels at `rate` Hz: about
    /// `AHEAD_SECS` of audio, within `POOL_BYTES` for all channels, at least two.
    pub(crate) fn ahead_chunks(n: usize, rate: u32) -> usize {
        let by_secs = (rate.max(1) as usize * RecBuf::AHEAD_SECS).div_ceil(REC_CHUNK);
        let by_bytes = RecBuf::POOL_BYTES / (n.max(1) * REC_CHUNK * 4);
        by_secs.min(by_bytes).max(2)
    }

    /// A take for `n` channels at `rate` Hz, its pool already filled; None when the memory for
    /// it can't be had (the recording is refused, never a crash).
    pub fn new(n: usize, rate: u32) -> Option<RecBuf> {
        let ahead = RecBuf::ahead_chunks(n, rate);
        static NEXT_TAKE: AtomicU64 = AtomicU64::new(1);
        let mut r = RecBuf {
            id: NEXT_TAKE.fetch_add(1, Ordering::Relaxed),
            chans: (0..n).map(|_| RecChannel::default()).collect(),
            pool: vec![],
            ahead,
            overrun: false,
            fits: Vec::new(),
            t0: Some(Instant::now()),
        };
        r.fits.try_reserve_exact(MAX_FITS).ok()?;
        let want = r.chunks_wanted();
        for _ in 0..want {
            r.pool.push(RecBuf::chunk()?);
        }
        r.reserve_lists();
        Some(r)
    }

    /// This take's identity (see `Owed`).
    pub fn id(&self) -> u64 {
        self.id
    }

    /// A new chunk of silence with every page written once (so the callback's first write never
    /// faults); None when the memory can't be had.
    pub fn chunk() -> Option<Box<[f32]>> {
        let mut v: Vec<f32> = Vec::new();
        v.try_reserve_exact(REC_CHUNK).ok()?;
        v.resize(REC_CHUNK, 0.0);
        let mut c = v.into_boxed_slice();
        for i in (0..REC_CHUNK).step_by(1024) {
            // SAFETY: `i` is inside the slice; a volatile write so the touch is not optimised out
            unsafe { std::ptr::write_volatile(c.as_mut_ptr().add(i), 0.0) };
        }
        Some(c)
    }

    /// How many more chunks the pool should get (none while it holds enough).
    pub fn chunks_wanted(&self) -> usize {
        (self.chans.len() * self.ahead).saturating_sub(self.pool.len())
    }

    /// Hand in chunks made outside the lock (never past what the pool should hold: two
    /// fillers at once never double it), and keep spare room in every chunk list.
    pub fn give(&mut self, mut chunks: Vec<Box<[f32]>>) {
        chunks.truncate(self.chunks_wanted());
        self.pool.extend(chunks);
        self.reserve_lists();
    }

    fn reserve_lists(&mut self) {
        let spare = self.ahead * 2;
        for c in self.chans.iter_mut() {
            if c.chunks.capacity() - c.chunks.len() < spare {
                c.chunks.reserve(spare * 2);
            }
        }
    }

    /// Store one sample in channel `c` if there is room (never allocates).
    fn put(chans: &mut [RecChannel], pool: &mut Vec<Box<[f32]>>, c: usize, v: f32) -> bool {
        let Some(ch) = chans.get_mut(c) else { return true };
        let full = ch.chunks.last().is_none_or(|_| ch.fill >= REC_CHUNK);
        if full {
            if ch.chunks.len() == ch.chunks.capacity() {
                return false;
            }
            let Some(next) = pool.pop() else { return false };
            ch.chunks.push(next);
            ch.fill = 0;
        }
        if let Some(last) = ch.chunks.last_mut() {
            last[ch.fill] = v;
            ch.fill += 1;
        }
        true
    }

    /// Write up to `n` owed samples of silence on channel `c` by moving its fill on: a chunk
    /// is silence where it was not written yet, so this is no work per sample (REVIEW item
    /// 268). At most one new chunk per call, so every channel gets its turn at the pool and a
    /// callback never does a long loop. Returns how many were written.
    fn skip(chans: &mut [RecChannel], pool: &mut Vec<Box<[f32]>>, c: usize, n: usize) -> usize {
        let Some(ch) = chans.get_mut(c) else { return n };
        if ch.chunks.last().is_none_or(|_| ch.fill >= REC_CHUNK) {
            if ch.chunks.len() == ch.chunks.capacity() {
                return 0;
            }
            let Some(next) = pool.pop() else { return 0 };
            ch.chunks.push(next);
            ch.fill = 0;
        }
        let adv = n.min(REC_CHUNK - ch.fill);
        ch.fill += adv;
        adv
    }

    /// Owe `frames` of silence on channels `first..first + n` (an input block that was given
    /// up on): written before the next samples, or at the end. Marks the take as having lost
    /// samples.
    pub fn owe(&mut self, first: usize, n: usize, frames: usize) {
        for ch in self.chans.iter_mut().skip(first).take(n) {
            ch.missed = ch.missed.saturating_add(frames);
        }
        if frames > 0 {
            self.overrun = true;
        }
    }

    /// A block of the device whose channels start at `first` arrived at `at` and leaves its
    /// count at `frames` (from its input callback, holding the lock: never allocates; past
    /// `MAX_FITS` devices nothing is noted).
    pub fn note_block(&mut self, first: usize, at: Instant, frames: usize, rate: f64) {
        let t0 = *self.t0.get_or_insert(at);
        let t = at.saturating_duration_since(t0).as_secs_f64();
        if let Some(f) = self.fits.iter_mut().find(|f| f.first == first) {
            f.block(t, frames as f64, rate);
        } else if self.fits.len() < self.fits.capacity() {
            let mut f = ClockFit { first, ..Default::default() };
            f.block(t, frames as f64, rate);
            self.fits.push(f);
        }
    }

    /// Each input device's fit (see `note_block`).
    pub fn clock_fits(&self) -> &[ClockFit] {
        &self.fits
    }

    /// Frames in channel `c` so far: stored, then owed as silence.
    pub fn len_of(&self, c: usize) -> usize {
        self.chans.get(c).map_or(0, |ch| ch.len())
    }

    /// Append one sample to channel `c` (from an input callback: never allocates). Samples that
    /// found no room before are written first, as silence.
    pub fn push(&mut self, c: usize, v: f32) {
        let Some(missed) = self.chans.get(c).map(|ch| ch.missed) else { return };
        let left = if missed > 0 { missed - RecBuf::skip(&mut self.chans, &mut self.pool, c, missed) } else { 0 };
        let stored = left == 0 && RecBuf::put(&mut self.chans, &mut self.pool, c, v);
        let ch = &mut self.chans[c];
        ch.missed = left + usize::from(!stored);
        if !stored {
            self.overrun = true;
        }
    }

    pub fn channels(&self) -> usize {
        self.chans.len()
    }

    /// Frames recorded so far on the shortest channel.
    pub fn frames(&self) -> usize {
        self.chans
            .iter()
            .map(|c| c.chunks.len().saturating_sub(1) * REC_CHUNK + if c.chunks.is_empty() { 0 } else { c.fill })
            .min()
            .unwrap_or(0)
    }

    /// The lowest and highest sample of channel `c` in frames `a..b` (the live overview).
    pub fn min_max(&self, c: usize, a: usize, b: usize) -> (f32, f32) {
        let Some(ch) = self.chans.get(c) else { return (0.0, 0.0) };
        let mut mm = (f32::MAX, f32::MIN);
        for i in a..b {
            let Some(k) = ch.chunks.get(i / REC_CHUNK) else { break };
            let v = k[i % REC_CHUNK];
            mm = (mm.0.min(v), mm.1.max(v));
        }
        mm
    }

    /// The take as plain channels: everything stored, then the silence still owed (so every
    /// channel is as long as the time it recorded). Channel by channel, each one's chunks given
    /// back as soon as it is joined (the copy costs one channel more, not a second take); a
    /// channel whose memory can't be had stops the join and every sample is kept as it is, to be
    /// written to a file (`Unjoined`, ISSUES #798: the join asked unchecked, and with too little
    /// memory left the program ended instead of keeping the take).
    pub fn take(self) -> Result<Vec<Vec<f32>>, Unjoined> {
        let mut joined: Vec<Vec<f32>> = Vec::new();
        let mut rest = self.chans.into_iter();
        if joined.try_reserve_exact(rest.len()).is_err() {
            return Err(Unjoined { joined, rest: rest.collect(), rate: 0, skip: 0 });
        }
        while let Some(c) = rest.next() {
            let n = c.chunks.len();
            let mut out: Vec<f32> = Vec::new();
            #[cfg(test)]
            let refused = JOIN_REFUSED_AT_TEST.with(|r| r.get()) == Some(joined.len());
            #[cfg(not(test))]
            let refused = false;
            if refused || out.try_reserve_exact(c.len()).is_err() {
                let mut left = vec![c];
                left.extend(rest);
                return Err(Unjoined { joined, rest: left, rate: 0, skip: 0 });
            }
            for (i, k) in c.chunks.iter().enumerate() {
                let len = if i + 1 == n { c.fill } else { REC_CHUNK };
                out.extend_from_slice(&k[..len.min(k.len())]);
            }
            out.resize(out.len() + c.missed, 0.0);
            joined.push(out);
        }
        Ok(joined)
    }
}

#[cfg(test)]
thread_local! {
    /// For tests: the channel whose join "finds no memory" on this thread (ISSUES #798).
    pub static JOIN_REFUSED_AT_TEST: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

impl RecChannel {
    /// Samples in this channel: stored, then owed as silence.
    fn len(&self) -> usize {
        let n = self.chunks.len();
        n.saturating_sub(1) * REC_CHUNK + if n == 0 { 0 } else { self.fill } + self.missed
    }

    /// Sample `i` (silence past what was stored).
    fn at(&self, i: usize) -> f32 {
        let n = self.chunks.len();
        let stored = n.saturating_sub(1) * REC_CHUNK + if n == 0 { 0 } else { self.fill };
        if i >= stored {
            return 0.0;
        }
        self.chunks.get(i / REC_CHUNK).and_then(|k| k.get(i % REC_CHUNK)).copied().unwrap_or(0.0)
    }
}

/// A take whose join at Stop found no memory: the channels joined so far and the rest still in
/// their chunks, every sample kept. `write_wav` streams it to a file with no copy of the take
/// (ISSUES #798).
pub struct Unjoined {
    joined: Vec<Vec<f32>>,
    rest: Vec<RecChannel>,
    /// The take's rate and the frames recorded before the timeline moved (`cut_lead`), set by
    /// `stop_recording_checked`.
    pub rate: u32,
    skip: usize,
}

impl std::fmt::Debug for Unjoined {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Unjoined({} channels, {} frames)", self.channels(), self.frames())
    }
}

impl Unjoined {
    pub fn channels(&self) -> usize {
        self.joined.len() + self.rest.len()
    }

    /// Frames the file will hold (the longest channel, less the lead cut).
    pub fn frames(&self) -> usize {
        let a = self.joined.iter().map(|c| c.len()).max().unwrap_or(0);
        let b = self.rest.iter().map(|c| c.len()).max().unwrap_or(0);
        a.max(b).saturating_sub(self.skip)
    }

    fn sample(&self, c: usize, i: usize) -> f32 {
        match self.joined.get(c) {
            Some(v) => v.get(i).copied().unwrap_or(0.0),
            None => self.rest.get(c - self.joined.len()).map(|r| r.at(i)).unwrap_or(0.0),
        }
    }

    /// Write the take as a 32-bit float WAV (RF64 past 4 GB) at `path`, sample by sample through
    /// a small buffer; the frames written. A file left half written is removed.
    pub fn write_wav(&self, path: &std::path::Path) -> Result<usize, String> {
        use std::io::Write;
        let chs = u16::try_from(self.channels()).map_err(|_| "too many channels for a WAV file".to_string())?;
        let n = self.frames();
        let head = craft_audio::wav_float_header(self.rate, chs, n as u64).map_err(|e| e.to_string())?;
        let write = || -> std::io::Result<()> {
            let f = std::fs::OpenOptions::new().write(true).create_new(true).open(path)?;
            let mut w = std::io::BufWriter::with_capacity(1 << 20, f);
            w.write_all(&head)?;
            for i in self.skip..self.skip + n {
                for c in 0..usize::from(chs) {
                    w.write_all(&self.sample(c, i).to_le_bytes())?;
                }
            }
            w.into_inner().map_err(|e| e.into_error())?.sync_all()
        };
        match write() {
            Ok(()) => Ok(n),
            Err(e) => {
                if e.kind() != std::io::ErrorKind::AlreadyExists {
                    let _ = std::fs::remove_file(path);
                }
                Err(e.to_string())
            }
        }
    }
}

/// Cut from the start of a take what was recorded while the play position was held for `wait`
/// output frames (at `out_rate`; the take is at `rec_rate`), so the take starts where the
/// timeline did (REVIEW item 302).
pub fn cut_lead(rec: &mut [Vec<f32>], wait: usize, out_rate: u32, rec_rate: u32) {
    if wait == 0 || out_rate == 0 {
        return;
    }
    let k = (wait as f64 * rec_rate as f64 / out_rate as f64).round() as usize;
    for c in rec.iter_mut() {
        c.drain(..k.min(c.len()));
    }
}

/// The extra input devices' channels (`extra`: first channel and count of each) brought to the
/// main device's clock: each device's frames a second are fitted to its blocks' arrival times
/// (`fits`, see `ClockFit`), an extra device's rate against the main one's is the ratio, and a
/// device whose drift over the take comes to more than 2 frames (and is clear of the fits'
/// scatter) has its channels resampled to that rate, sample `i` of the take from its own sample
/// `i × rate`. Cut or padded at the end only, a device drifted through the take: 360 ms an hour at
/// 100 ppm (ISSUES #797). Devices on one clock (word clock) are left to `even_out`.
pub fn follow_clocks(rec: &mut [Vec<f32>], extra: &[(usize, usize)], fits: &[ClockFit]) {
    let Some(n) = rec.first().map(|c| c.len()) else {
        return;
    };
    let Some((main, main_se)) = fits.iter().find(|f| f.first == 0).and_then(|f| f.rate()) else {
        return;
    };
    if main <= 0.0 {
        return;
    }
    for &(first, count) in extra {
        let Some((own, own_se)) = fits.iter().find(|f| f.first == first).and_then(|f| f.rate()) else {
            continue;
        };
        let rate = own / main;
        let stderr = rate * ((own_se / own.max(1e-9)).powi(2) + (main_se / main).powi(2)).sqrt();
        if !rate.is_finite() || (rate - 1.0).abs() <= 4.0 * stderr || (rate - 1.0).abs() * n as f64 <= 2.0 || !(0.9..1.1).contains(&rate) {
            continue;
        }
        for c in rec.iter_mut().skip(first).take(count) {
            if let Some(r) = resample_to(c, n, rate) {
                *c = r;
            }
        }
    }
}

/// `n` samples of `x` read at `step` of its samples a sample (4-point Catmull-Rom between them;
/// past its end, silence); None when the memory for it can't be had (the channel is then left to
/// be cut or padded).
fn resample_to(x: &[f32], n: usize, step: f64) -> Option<Vec<f32>> {
    let mut out = Vec::new();
    out.try_reserve_exact(n).ok()?;
    let m = x.len();
    if m == 0 || n == 0 {
        return Some(out);
    }
    let at = |i: isize| x[i.clamp(0, m as isize - 1) as usize];
    for i in 0..n {
        let p = i as f64 * step;
        // a hair past the last sample (the fit's last digits) holds it; further on is silence
        if p > (m - 1) as f64 + 0.5 {
            out.push(0.0);
            continue;
        }
        let k = p.floor() as isize;
        let t = (p - k as f64) as f32;
        let (a, b, c, d) = (at(k - 1), at(k), at(k + 1), at(k + 2));
        out.push(b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a))));
    }
    Some(out)
}

/// Gives every channel of a take the first channel's length: cut, or padded with silence.
pub fn even_out(rec: &mut [Vec<f32>]) {
    let Some(n) = rec.first().map(|c| c.len()) else {
        return;
    };
    for ch in rec.iter_mut().skip(1) {
        ch.resize(n, 0.0);
    }
}

fn dev_name(d: &cpal::Device) -> String {
    d.description()
        .map(|x| x.name().to_string())
        .unwrap_or_else(|_| "Unknown device".into())
}

pub fn list_devices(input: bool) -> Vec<String> {
    let host = cpal::default_host();
    let devs = if input {
        host.input_devices().map(|d| d.collect::<Vec<_>>())
    } else {
        host.output_devices().map(|d| d.collect::<Vec<_>>())
    };
    devs.map(|v| v.iter().map(dev_name).collect())
        .unwrap_or_default()
}

impl Engine {
    pub fn new() -> Self {
        Engine {
            shared: Arc::new(Mutex::new(Shared::new())),
            out_stream: None,
            in_stream: None,
            out_device_name: "(none)".into(),
            in_device_name: "(none)".into(),
            out_choice: None,
            in_choice: None,
            ctx: None,
            wake: Arc::new(AtomicBool::new(false)),
            lost: Arc::new(DeviceWatch::default()),
            lost_in: Arc::new(DeviceWatch::default()),
            out_block_us: Arc::new(AtomicU64::new(0)),
            simulated: false,
            rate_changed: false,
            in_failed: false,
            in_known: 0,
            in_probe: None,
            probe_tries: 0,
            extra_outs: vec![],
            extra_ins: vec![],
            extra_out_streams: vec![],
            extra_in_streams: vec![],
            extra_out_note: vec![],
            extra_in_note: vec![],
        }
    }

    /// Every live chain's missing copies made, and what late track workers kept off done (see
    /// `Shared::top_up`), here on the interface thread (ISSUES #781, #832). The copies are of the
    /// settings a slot holds with lists (an EQ's bands, a curve's points): small, made under the
    /// lock.
    pub fn top_up_copies(&self) {
        let mut ready = self.ready_owed();
        self.lock().top_up(&mut ready);
    }

    /// What late track workers kept off, done once they finish (each frame; see
    /// `Shared::catch_up_owed`).
    pub fn catch_up_owed(&self) {
        let mut ready = self.ready_owed();
        self.lock().catch_up_owed(&mut ready);
    }

    /// The processors a sync late workers kept off needs, built outside the lock (`Ready`).
    fn ready_owed(&self) -> Ready {
        let wants = self.lock().owed_wants();
        Ready::make(wants)
    }

    /// The processors `Shared::set_rack_with` needs for `slots`, playing `channels` channels,
    /// built here, outside the lock: only the question which takes it (ISSUES #930).
    pub fn ready_rack(&self, slots: &[EffectSlot], channels: usize) -> Ready {
        let wants = {
            let s = self.lock();
            s.rack.wants(slots, s.out_rate as f32, channels)
        };
        Ready::make(Some(wants))
    }

    /// The same for `Shared::sync_mix_chains_with` and the mix it is to play.
    pub fn ready_mix(&self, mix: &crate::session::Mix) -> Ready {
        let wants = {
            let mut s = self.lock();
            let rate = s.out_rate as f32;
            s.cache.wants(mix, rate)
        };
        Ready::make(wants)
    }

    /// Play the file through `effect` (a dialog's; None: no longer). See
    /// `Shared::set_preview_with`; what it needs is built outside the lock.
    pub fn set_preview(&self, effect: Option<Vec<EffectSlot>>) {
        let wants = {
            let s = self.lock();
            let channels = if let Source::File(d) = &s.source { d.channels() } else { 2 };
            let none = Chain::default();
            let chain = s.preview_chain.as_ref().map_or(&none, |c| &c.1);
            effect.as_ref().map(|e| chain.wants(e, s.out_rate as f32, channels)).unwrap_or_default()
        };
        let mut ready = Ready::make(Some(wants));
        self.lock().set_preview_with(effect, &mut ready);
    }

    /// For tests: what the engine shares with the audio callback, to look at its lock.
    #[cfg(test)]
    pub(crate) fn shared_for_test(&self) -> Arc<Mutex<Shared>> {
        self.shared.clone()
    }

    /// For tests: the session's live chains.
    #[cfg(test)]
    pub(crate) fn with_cache<R>(&self, f: impl FnOnce(&mut ChainCache) -> R) -> R {
        f(&mut self.lock().cache)
    }

    /// For tests: the file rack's live chain.
    #[cfg(test)]
    pub(crate) fn with_rack_chain<R>(&self, f: impl FnOnce(&mut Chain) -> R) -> R {
        f(&mut self.lock().rack)
    }

    /// Silence everything the effects still hold, with the slow part outside the engine's lock
    /// (REVIEW item 2: built-in effects are rebuilt and plug-ins fed up to 4 s of silence, and
    /// the audio callbacks waited on the lock all that time). The chains are taken out under a
    /// short lock (playback pauses meanwhile), emptied here, and put back.
    pub fn flush_effects(&self) {
        self.flush_effects_then(|_| {});
    }

    /// `flush_effects`, then `after` (a new position, a new end) under the same lock that puts
    /// the chains back: no block at the old position reaches the cleared effects in between
    /// (their tail then played at the new start; ISSUES #341).
    pub fn flush_effects_then(&self, after: impl FnOnce(&mut Shared)) {
        self.flush_outside(
            |rack, cache| {
                rack.flush();
                cache.flush();
            },
            after,
        );
    }

    /// Playback of the session starts at `t` with `after`: its effects start at their lanes' values there
    /// (`ChainCache::start_lanes`), and hold no sound of elsewhere any more (`flush`).
    pub fn start_effects(&self, t: f64, flush: bool, after: impl FnOnce(&mut Shared)) {
        let mix = match &self.lock().source {
            Source::Mix(m) => Some(m.clone()),
            _ => None,
        };
        let stands = |mix: &Arc<Mix>| self.lock().cache.lanes_to_start(mix, t).is_empty();
        if !flush && mix.as_ref().is_none_or(stands) {
            return after(&mut self.lock());
        }
        self.flush_outside(
            |rack, cache| {
                if flush {
                    rack.flush();
                    cache.flush();
                }
                if let Some(mix) = &mix {
                    cache.start_lanes(mix, t);
                }
            },
            after,
        );
    }

    /// `flush_effects_then` with the work given (tests look at the lock while it runs). While
    /// playback pauses for it, the input goes on recording: the paused time is made up for as a
    /// missed output block's is, so playback keeps time with the take (ISSUES #341).
    pub(crate) fn flush_outside(&self, work: impl FnOnce(&mut Chain, &mut ChainCache), after: impl FnOnce(&mut Shared)) {
        let (mut rack, mut cache, playing, began) = {
            let mut s = self.lock();
            s.preview_chain = None;
            // no worker may still be rendering the chains flushed outside the lock (ISSUES #821):
            // while one is, the flush waits for a later frame, and what follows it (a new
            // position, Play) happens now all the same (ISSUES #838); and while the chains are
            // still those from before an edit (ISSUES #965)
            if !s.can_flush() {
                s.flush_owed = true;
                after(&mut s);
                return;
            }
            let playing = std::mem::replace(&mut s.playing, false);
            let began = Instant::now();
            (std::mem::take(&mut s.rack), std::mem::replace(&mut s.cache, ChainCache::live()), playing, began)
        };
        work(&mut rack, &mut cache);
        let mut s = self.lock();
        s.rack = rack;
        s.cache = cache;
        s.playing = playing || s.playing;
        if playing {
            let frames = (began.elapsed().as_secs_f64() * s.out_rate.max(1) as f64) as usize;
            s.skip_frames(frames);
        }
        after(&mut s);
    }

    /// For tests: the extra inputs opened again with none listed (no device is touched).
    #[cfg(test)]
    pub fn reopen_extra_inputs_for_test(&mut self) {
        self.extra_ins.clear();
        self.open_extra_inputs(&cpal::default_host(), 2, 48000);
    }

    /// Extra devices that could not be opened, and why (shown in Preferences).
    pub fn extra_note(&self) -> Vec<String> {
        self.extra_out_note.iter().chain(&self.extra_in_note).cloned().collect()
    }

    pub fn lock(&self) -> std::sync::MutexGuard<'_, Shared> {
        crate::console::lock(&self.shared)
    }

    /// Clear the engine's peak holds and clip lights (UI thread).
    pub fn reset_meters(&self) {
        self.lock().reset_meters();
    }

    pub fn ensure_output(&mut self) {
        // tests drive the whole app but never open the sound card, nor does the stress test
        if self.out_stream.is_some() || cfg!(test) || self.simulated {
            return;
        }
        if let Err(e) = self.start_output() {
            self.lock().error = Some(format!("Audio output unavailable: {e}"));
        }
    }

    /// Whether an output device was lost since the last call (and forget it).
    pub fn take_device_lost(&self) -> bool {
        self.lost.take()
    }

    /// Whether an input device was lost since the last call (and forget it).
    pub fn take_input_lost(&self) -> bool {
        self.lost_in.take()
    }

    /// Mark the output lost, as its error callback does (tests use it).
    #[cfg(test)]
    pub fn mark_device_lost(&self) {
        self.lost.report(self.lost.token());
    }

    /// Mark an input lost, as its error callback does (tests use it).
    #[cfg(test)]
    pub fn mark_input_lost(&self) {
        self.lost_in.report(self.lost_in.token());
    }

    /// Close the input so the next `set_listening` opens it again.
    pub fn drop_input(&mut self) {
        // errors from the streams closed here are theirs, not the next ones' (REVIEW item 297)
        self.lost_in.renew();
        self.in_stream = None;
        self.extra_in_streams.clear();
        self.in_failed = false;
    }

    pub fn restart_output(&mut self) {
        self.out_stream = None;
        self.extra_out_streams.clear();
        self.ensure_output();
    }

    fn start_output(&mut self) -> Result<(), String> {
        // the streams opened from here on are the ones whose errors count (REVIEW item 297)
        self.lost.renew();
        let host = cpal::default_host();
        let device = match &self.out_choice {
            Some(name) => host
                .output_devices()
                .map_err(|e| e.to_string())?
                .find(|d| &dev_name(d) == name)
                .or_else(|| host.default_output_device()),
            None => host.default_output_device(),
        }
        .ok_or("no output device")?;
        self.out_device_name = dev_name(&device);
        // every channel the device offers, not only the system's mix format
        let def = device.default_output_config().map_err(|e| e.to_string())?;
        let sup = match device.supported_output_configs() {
            Ok(list) => widest(def, list),
            Err(_) => def,
        };
        let fmt = sup.sample_format();
        let config: cpal::StreamConfig = sup.config();
        let main = (config.channels as usize).clamp(1, MAX_CHANNELS);
        let changed = {
            let mut s = self.lock();
            let changed = s.out_rate != config.sample_rate;
            s.out_rate = config.sample_rate;
            // effects built for the old rate (delay lengths, filter coefficients) are rebuilt
            if changed {
                s.reset_chains();
            }
            s.main_out = main;
            s.out_channels = main;
            s.extra_out.clear();
            changed
        };
        if changed {
            self.rate_changed = true;
        }
        let stream = match fmt {
            cpal::SampleFormat::F32 => self.build_out::<f32>(&device, config)?,
            cpal::SampleFormat::I16 => self.build_out::<i16>(&device, config)?,
            cpal::SampleFormat::U16 => self.build_out::<u16>(&device, config)?,
            cpal::SampleFormat::I32 => self.build_out::<i32>(&device, config)?,
            cpal::SampleFormat::F64 => self.build_out::<f64>(&device, config)?,
            other => return Err(format!("unsupported sample format {other}")),
        };
        stream.play().map_err(|e| e.to_string())?;
        self.out_stream = Some(stream);
        self.open_extra_outputs(&host, main, config.sample_rate);
        Ok(())
    }

    /// Open the extra output devices: each takes the numbered outputs after the ones before it,
    /// at the main device's rate. A device that can't run at that rate is left out and named
    /// in `extra_note`.
    fn open_extra_outputs(&mut self, host: &cpal::Host, main: usize, rate: u32) {
        self.extra_out_streams.clear();
        self.extra_out_note.clear();
        let mut first = main;
        for name in self.extra_outs.clone() {
            if Some(&name) == self.out_choice.as_ref() || name == self.out_device_name {
                continue;
            }
            let Some(device) = host.output_devices().ok().and_then(|mut it| it.find(|d| dev_name(d) == name)) else {
                self.extra_out_note.push(format!("{name}: not connected"));
                continue;
            };
            let Some(sup) = device.supported_output_configs().ok().and_then(|l| at_rate(l, rate)) else {
                self.extra_out_note.push(format!("{name}: can't run at {rate} Hz"));
                continue;
            };
            if first + sup.channels() as usize > MAX_CHANNELS {
                self.extra_out_note.push(format!("{name}: more than {MAX_CHANNELS} outputs"));
                continue;
            }
            let k = self.lock().extra_out.len();
            let config: cpal::StreamConfig = sup.config();
            let built = match sup.sample_format() {
                cpal::SampleFormat::F32 => self.build_extra_out::<f32>(&device, config, k),
                cpal::SampleFormat::I16 => self.build_extra_out::<i16>(&device, config, k),
                cpal::SampleFormat::U16 => self.build_extra_out::<u16>(&device, config, k),
                cpal::SampleFormat::I32 => self.build_extra_out::<i32>(&device, config, k),
                cpal::SampleFormat::F64 => self.build_extra_out::<f64>(&device, config, k),
                other => Err(format!("unsupported sample format {other}")),
            };
            match built.and_then(|st| st.play().map(|_| st).map_err(|e| e.to_string())) {
                Ok(st) => {
                    let chans = device_channels(config.channels);
                    let mut s = self.lock();
                    s.extra_out.push(ExtraOut::new(first, chans, rate));
                    first += chans;
                    s.out_channels = first;
                    drop(s);
                    self.extra_out_streams.push(st);
                }
                Err(e) => self.extra_out_note.push(format!("{name}: {e}")),
            }
        }
    }

    /// An extra output device's stream: it plays what the main device's callback left in its
    /// ring (`ExtraOut`), silence while the ring fills or runs dry.
    fn build_extra_out<T>(&self, device: &cpal::Device, config: cpal::StreamConfig, k: usize) -> Result<cpal::Stream, String>
    where
        T: cpal::SizedSample + cpal::FromSample<f32>,
    {
        let shared = self.shared.clone();
        let lost = self.lost.clone();
        let era = lost.token();
        let chans = device_channels(config.channels);
        let rate = config.sample_rate.max(1) as f64;
        let mut player = ExtraPlayer::new(k, chans, rate);
        device
            .build_output_stream(
                config,
                move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                    flush_denormals_to_zero();
                    player.block(&shared, data);
                },
                move |e| {
                    eprintln!("audio output error (extra device): {e}");
                    if device_gone(&e) {
                        lost.report(era);
                    }
                },
                None,
            )
            .map_err(|e| e.to_string())
    }

    /// Keep `ctx` as the window to wake, and start the thread that, every 15 ms, does
    /// `waker_step` and asks the window to redraw when an audio callback set the flag.
    pub fn start_waker(&mut self, ctx: egui::Context) {
        self.ctx = Some(ctx.clone());
        let (shared, wake) = (Arc::downgrade(&self.shared), self.wake.clone());
        let _ = std::thread::Builder::new().name("audiocraft-audio-waker".into()).spawn(move || loop {
            std::thread::sleep(Duration::from_millis(15));
            if waker_step(&shared, &wake) {
                ctx.request_repaint();
            }
        });
    }

    fn build_out<T>(
        &self,
        device: &cpal::Device,
        config: cpal::StreamConfig,
    ) -> Result<cpal::Stream, String>
    where
        T: cpal::SizedSample + cpal::FromSample<f32>,
    {
        let shared = self.shared.clone();
        let lost = self.lost.clone();
        let era = lost.token();
        // never 0: a driver reporting no channels would split the buffer into 0-sized frames
        // and panic the audio thread (REVIEW item 60)
        let chans = device_channels(config.channels);
        let wake = self.wake.clone();
        let rate = config.sample_rate.max(1) as f64;
        let out_block = self.out_block_us.clone();
        device
            .build_output_stream(
                config,
                output_callback::<T>(shared, chans, rate, out_block, wake),
                move |e| {
                    eprintln!("audio output error: {e}");
                    if device_gone(&e) {
                        lost.report(era);
                    }
                },
                None,
            )
            .map_err(|e| e.to_string())
    }

    /// Keep the input device open (for armed-track meters and input monitoring) or close it.
    /// It never closes while recording. Errors are kept in `error` once, not every frame.
    pub fn set_listening(&mut self, on: bool) {
        if on && self.in_stream.is_none() {
            if cfg!(test) {
                return;
            }
            if let Err(e) = self.open_input() {
                self.lock().error = Some(format!("Audio input unavailable: {e}"));
                // don't retry every frame
                self.in_failed = true;
            }
        } else if !on && self.in_stream.is_some() && !self.lock().recording {
            self.in_stream = None;
            self.extra_in_streams.clear();
            let mut s = self.lock();
            s.in_channels = 0;
            s.in_peaks.clear();
            s.in_meter = [0.0; 2];
        }
    }

    /// How many input channels the chosen input device has (2 until it has been asked).
    pub fn input_channel_count(&self) -> usize {
        let open = self.lock().in_channels;
        if open > 0 {
            open
        } else if self.in_known > 0 {
            self.in_known
        } else {
            2
        }
    }

    /// Ask the input device how many channels it has (once; again after another device is
    /// chosen). Never in tests.
    pub fn probe_input_channels(&mut self) {
        if self.in_known > 0 || cfg!(test) {
            return;
        }
        // asking the sound system can take a moment: it runs on its own thread, so the
        // window never waits for it (the menus show 2 inputs until the answer comes)
        if self.take_probe_answer() {
            return;
        }
        let choice = self.in_choice.clone();
        let extras = self.extra_ins.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let started = crate::par::spawn("input-probe", move || {
                let host = cpal::default_host();
                let device = match &choice {
                    Some(name) => host
                        .input_devices()
                        .ok()
                        .and_then(|mut it| it.find(|d| &dev_name(d) == name))
                        .or_else(|| host.default_input_device()),
                    None => host.default_input_device(),
                };
                let widest_of = |d: &cpal::Device| {
                    let def = d.default_input_config().ok()?;
                    Some(match d.supported_input_configs() {
                        Ok(list) => widest(def, list),
                        Err(_) => def,
                    })
                };
                let main = device.as_ref().and_then(widest_of);
                let mut n = main.as_ref().map(|c| c.channels().max(1) as usize).unwrap_or(2);
                if let Some(rate) = main.map(|c| c.sample_rate()) {
                    let main_name = device.as_ref().map(dev_name);
                    for name in &extras {
                        if Some(name) == main_name.as_ref() {
                            continue;
                        }
                        let d = host.input_devices().ok().and_then(|mut it| it.find(|d| &dev_name(d) == name));
                        if let Some(c) = d.and_then(|d| d.supported_input_configs().ok()).and_then(|l| at_rate(l, rate)) {
                            n += c.channels() as usize;
                        }
                    }
                }
                let _ = tx.send(n.min(MAX_CHANNELS));
            });
        // waited on only when it started: a probe that never started (or ended without an
        // answer) is asked again, a few times (ISSUES #375: the inputs stayed at 2)
        match started {
            Ok(_) => self.in_probe = Some(rx),
            Err(_) => self.note_probe_failed(),
        }
    }

    /// The input probe's answer, when it came: true while it is still awaited.
    fn take_probe_answer(&mut self) -> bool {
        let Some(rx) = &self.in_probe else { return false };
        match rx.try_recv() {
            Ok(n) => {
                self.in_known = n.max(1);
                self.in_probe = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.in_probe = None;
                self.note_probe_failed();
            }
        }
        true
    }

    /// A probe that gave no answer: tried again up to three times, then two inputs are assumed.
    fn note_probe_failed(&mut self) {
        self.probe_tries = self.probe_tries.saturating_add(1);
        if self.probe_tries >= 3 {
            self.in_known = 2;
        }
    }

    pub fn input_failed(&self) -> bool {
        self.in_failed
    }

    /// Another input device was chosen: reopen on the next frame that needs the input.
    pub fn restart_input(&mut self) {
        self.in_known = 0;
        self.in_probe = None;
        self.probe_tries = 0;
        if !self.lock().recording {
            self.in_stream = None;
            self.extra_in_streams.clear();
            self.lock().in_channels = 0;
        }
        self.in_failed = false;
    }

    /// Start capturing into the take buffer (the input opens if it is not open yet).
    pub fn start_recording(&mut self) -> Result<(), String> {
        if cfg!(test) {
            return Err("no recording device in tests".into());
        }
        if self.in_stream.is_none() {
            self.in_failed = false;
            self.open_input()?;
        }
        self.begin_take(true)
    }

    /// A new take on the open input (its channels and rate as `open_input` set them), with the
    /// helper that keeps its pool filled when `helper` (the stress test also runs it without).
    pub(crate) fn begin_take(&mut self, helper: bool) -> Result<(), String> {
        let (n, rate) = {
            let s = self.lock();
            (s.in_channels.max(1), s.rec_rate)
        };
        // the take's chunks are made here, on the interface thread, never in the callback
        let take = RecBuf::new(n, rate).ok_or(
            "There is not enough free memory to start recording. Close other programs and try again.",
        )?;
        let number = {
            let mut s = self.lock();
            s.rec = take;
            s.rec_wait = 0;
            s.recording = true;
            s.rec_take = s.rec_take.wrapping_add(1);
            s.rec_take
        };
        // a helper keeps the pool filled while recording, whether the window draws or not
        // (minimized, a file dialog open: REVIEW items 182, 258)
        // one helper per take: it ends when its take ends (a quick Stop and Record never
        // leaves two filling one pool, REVIEW item 270); if the system gives no thread, the
        // interface's own top-up still fills the pool
        if helper {
            spawn_pool_helper(self.shared.clone(), number);
        }
        Ok(())
    }

    /// For the stress test: the input as a simulated device would open it: `main` channels on
    /// the main device and the extra devices' channel counts after them, at `rate`.
    pub(crate) fn simulate_input(&self, main: usize, extra: &[usize], rate: u32) {
        let mut s = self.lock();
        s.rec_rate = rate;
        let mut first = main;
        s.extra_in.clear();
        for n in extra {
            s.extra_in.push((first, *n));
            first += n;
        }
        s.in_channels = first;
        s.in_peaks = vec![0.0; first];
    }

    /// For the stress test: the output is a simulated device at `rate` (its thread calls
    /// `Shared::render`): no sound card is ever opened.
    pub(crate) fn simulate_output(&mut self, rate: u32) {
        self.simulated = true;
        self.lock().out_rate = rate;
    }

    /// For the stress test: `out_frames` of the output at `out_rate` passed before the play
    /// position moved, as a count-in does (what `cut_lead` takes off the take's start).
    pub(crate) fn simulate_wait(&self, out_frames: usize, out_rate: u32) {
        let mut s = self.lock();
        s.rec_wait = out_frames;
        s.out_rate = out_rate;
    }

    /// The engine's shared state and its wake flag, as the device callbacks get them (the
    /// stress test's simulated devices).
    pub(crate) fn shared_state(&self) -> (Arc<Mutex<Shared>>, Arc<AtomicBool>) {
        (self.shared.clone(), self.wake.clone())
    }

}

/// The helper that keeps take `number`'s chunk pool filled while it records, whether the window
/// draws or not; it ends with its take. False when the system gave no thread for it.
pub(crate) fn spawn_pool_helper(shared: Arc<Mutex<Shared>>, number: u64) -> bool {
    let mine = move |s: &Shared| s.recording && s.rec_take == number;
    std::thread::Builder::new()
        .name("audiocraft-recording-pool".into())
        .spawn(move || loop {
            std::thread::sleep(Duration::from_millis(100));
            let want = {
                let s = crate::console::lock(&shared);
                if !mine(&s) {
                    return;
                }
                s.rec.chunks_wanted()
            };
            if want == 0 {
                continue;
            }
            let chunks: Vec<Box<[f32]>> = (0..want).map_while(|_| RecBuf::chunk()).collect();
            let mut s = crate::console::lock(&shared);
            if !mine(&s) {
                return;
            }
            s.rec.give(chunks);
        })
        .is_ok()
}

impl Engine {
    /// Keep a recording's chunk pool filled (call every frame while recording): the chunks
    /// are made outside the engine lock, then handed in. False when the memory for them can't be
    /// had (the take is about to turn into silence: the app stops it, ISSUES #798).
    pub fn top_up_recording(&self) -> bool {
        let want = {
            let s = self.lock();
            if !s.recording {
                return true;
            }
            s.rec.chunks_wanted()
        };
        if want == 0 {
            return true;
        }
        let chunks: Vec<Box<[f32]>> = (0..want).map_while(|_| RecBuf::chunk()).collect();
        let short = chunks.len() < want;
        self.lock().rec.give(chunks);
        !short
    }

    fn open_input(&mut self) -> Result<(), String> {
        self.lost_in.renew();
        let host = cpal::default_host();
        let device = match &self.in_choice {
            Some(name) => host
                .input_devices()
                .map_err(|e| e.to_string())?
                .find(|d| &dev_name(d) == name)
                .or_else(|| host.default_input_device()),
            None => host.default_input_device(),
        }
        .ok_or("No input (microphone) device found")?;
        self.in_device_name = dev_name(&device);
        let def = device.default_input_config().map_err(|e| e.to_string())?;
        let sup = match device.supported_input_configs() {
            Ok(list) => widest(def, list),
            Err(_) => def,
        };
        let fmt = sup.sample_format();
        let config: cpal::StreamConfig = sup.config();
        let main = (config.channels as usize).clamp(1, MAX_CHANNELS);
        {
            let mut s = self.lock();
            s.rec_rate = config.sample_rate;
            s.in_channels = main;
            // the monitor ring's room for this input, made here and never in its callback
            // (REVIEW item 293)
            s.reserve_monitor();
            s.in_peaks = vec![0.0; main];
            s.extra_in.clear();
        }
        self.in_known = main;
        let stream = match fmt {
            cpal::SampleFormat::F32 => self.build_in::<f32>(&device, config)?,
            cpal::SampleFormat::I16 => self.build_in::<i16>(&device, config)?,
            cpal::SampleFormat::U16 => self.build_in::<u16>(&device, config)?,
            cpal::SampleFormat::I32 => self.build_in::<i32>(&device, config)?,
            // `widest` picks F64 too: it opens (REVIEW item 53)
            cpal::SampleFormat::F64 => self.build_in::<f64>(&device, config)?,
            other => return Err(format!("unsupported input format {other}")),
        };
        stream.play().map_err(|e| e.to_string())?;
        self.in_stream = Some(stream);
        self.open_extra_inputs(&host, main, config.sample_rate);
        Ok(())
    }

    /// Open the extra input devices: each takes the numbered inputs after the ones before it,
    /// at the main input's rate (others are named in `extra_note`).
    fn open_extra_inputs(&mut self, host: &cpal::Host, main: usize, rate: u32) {
        self.extra_in_streams.clear();
        self.extra_in_note.clear();
        let mut first = main;
        for name in self.extra_ins.clone() {
            if Some(&name) == self.in_choice.as_ref() || name == self.in_device_name {
                continue;
            }
            let Some(device) = host.input_devices().ok().and_then(|mut it| it.find(|d| dev_name(d) == name)) else {
                self.extra_in_note.push(format!("{name}: not connected"));
                continue;
            };
            let Some(sup) = device.supported_input_configs().ok().and_then(|l| at_rate(l, rate)) else {
                self.extra_in_note.push(format!("{name}: can't record at {rate} Hz"));
                continue;
            };
            if first + sup.channels() as usize > MAX_CHANNELS {
                self.extra_in_note.push(format!("{name}: more than {MAX_CHANNELS} inputs"));
                continue;
            }
            let config: cpal::StreamConfig = sup.config();
            let built = match sup.sample_format() {
                cpal::SampleFormat::F32 => self.build_extra_in::<f32>(&device, config, first),
                cpal::SampleFormat::I16 => self.build_extra_in::<i16>(&device, config, first),
                cpal::SampleFormat::U16 => self.build_extra_in::<u16>(&device, config, first),
                cpal::SampleFormat::I32 => self.build_extra_in::<i32>(&device, config, first),
                cpal::SampleFormat::F64 => self.build_extra_in::<f64>(&device, config, first),
                other => Err(format!("unsupported input format {other}")),
            };
            match built.and_then(|st| st.play().map(|_| st).map_err(|e| e.to_string())) {
                Ok(st) => {
                    let chans = device_channels(config.channels);
                    let mut s = self.lock();
                    s.extra_in.push((first, chans));
                    first += chans;
                    s.in_channels = first;
                    s.reserve_monitor();
                    if s.in_peaks.len() < first {
                        s.in_peaks.resize(first, 0.0);
                    }
                    drop(s);
                    self.extra_in_streams.push(st);
                }
                Err(e) => self.extra_in_note.push(format!("{name}: {e}")),
            }
        }
        self.in_known = first;
    }

    /// An extra input device's stream: its channels go into the take after the main device's,
    /// and onto the armed tracks' meters.
    fn build_extra_in<T>(&self, device: &cpal::Device, config: cpal::StreamConfig, first: usize) -> Result<cpal::Stream, String>
    where
        T: cpal::SizedSample,
        f32: cpal::FromSample<T>,
    {
        self.input_stream::<T>(device, config, " (extra device)", move |shared, data, chans, rate, owed, out_block_us| {
            extra_input_block(shared, data, chans, rate, first, owed, out_block_us);
        })
    }

    /// The main input device's stream.
    fn build_in<T>(&self, device: &cpal::Device, config: cpal::StreamConfig) -> Result<cpal::Stream, String>
    where
        T: cpal::SizedSample,
        f32: cpal::FromSample<T>,
    {
        let wake = self.wake.clone();
        self.input_stream::<T>(device, config, "", move |shared, data, chans, rate, owed, out_block_us| {
            main_input_block(shared, data, chans, rate, owed, out_block_us, &wake);
        })
    }

    /// An input device's stream whose blocks go to `on_block` (the shared state, the samples,
    /// the channels, the rate, what is owed, the output's block in microseconds); a device that
    /// went away is reported. `which` names it in an error.
    fn input_stream<T>(
        &self,
        device: &cpal::Device,
        config: cpal::StreamConfig,
        which: &'static str,
        mut on_block: impl FnMut(&Mutex<Shared>, &[T], usize, f64, &mut InputState, u64) + Send + 'static,
    ) -> Result<cpal::Stream, String>
    where
        T: cpal::SizedSample,
    {
        let shared = self.shared.clone();
        let lost = self.lost_in.clone();
        let era = lost.token();
        let chans = device_channels(config.channels);
        let rate = config.sample_rate.max(1) as f64;
        // blocks the lock was not had for in time, kept for the take (ISSUES #796), or owed
        let mut owed = InputState::new(chans, rate);
        let out_block = self.out_block_us.clone();
        device
            .build_input_stream(
                config,
                move |data: &[T], _: &cpal::InputCallbackInfo| {
                    on_block(&shared, data, chans, rate, &mut owed, out_block.load(Ordering::Relaxed));
                },
                move |e| {
                    eprintln!("audio input error{which}: {e}");
                    if device_gone(&e) {
                        lost.report(era);
                    }
                },
                None,
            )
            .map_err(|e| e.to_string())
    }
}

/// What an extra input device's callback does with a block (`build_extra_in`): the take's
/// channels `first..first + chans` and their meters. A function of its own, so the stress test
/// drives the very code the callback runs with a simulated device (`stress`).
pub(crate) fn extra_input_block<T>(shared: &Mutex<Shared>, data: &[T], chans: usize, rate: f64, first: usize, owed: &mut InputState, out_block_us: u64)
where
    T: cpal::SizedSample,
    f32: cpal::FromSample<T>,
{
    // never waits on the interface longer than the block lasts (REVIEW item 2)
    let Some(mut s) = lock_for_input(shared, data, chans, rate, first, owed, out_block_us) else {
        return;
    };
    if s.in_peaks.len() < first + chans {
        s.in_peaks.resize(first + chans, 0.0);
    }
    let mut per = [0.0f32; MAX_CHANNELS];
    for fr in data.chunks(chans) {
        for (c, v) in fr.iter().enumerate() {
            let f: f32 = <f32 as cpal::FromSample<T>>::from_sample_(*v);
            per[c.min(MAX_CHANNELS - 1)] = per[c.min(MAX_CHANNELS - 1)].max(f.abs());
            if s.recording {
                s.rec.push(first + c, f);
            }
        }
    }
    for (c, &p) in per.iter().enumerate().take(chans.min(MAX_CHANNELS)) {
        if let Some(pk) = s.in_peaks.get_mut(first + c) {
            *pk = p.max(*pk * 0.8);
        }
    }
}

/// What the main input device's callback does with a block (`build_in`): the take, the meters
/// and the input monitor. A function of its own, so the stress test drives the very code the
/// callback runs with a simulated device (`stress`).
pub(crate) fn main_input_block<T>(shared: &Mutex<Shared>, data: &[T], chans: usize, rate: f64, owed: &mut InputState, out_block_us: u64, wake: &AtomicBool)
where
    T: cpal::SizedSample,
    f32: cpal::FromSample<T>,
{
    // never waits on the interface longer than the block lasts (REVIEW item 2)
    let Some(mut s) = lock_for_input(shared, data, chans, rate, 0, owed, out_block_us) else {
        return;
    };
    let mut pk = [0.0f32; 2];
    // the extra devices' inputs follow this device's: keep their meters
    if s.in_peaks.len() < chans {
        s.in_peaks.resize(chans, 0.0);
    }
    // on the stack, never allocated in the callback (REVIEW item 19)
    let mut per = [0.0f32; MAX_CHANNELS];
    let monitoring = !s.monitors.is_empty();
    for fr in data.chunks(chans) {
        let mut mon = [0.0f32; 64];
        for (c, v) in fr.iter().enumerate() {
            let f: f32 = <f32 as cpal::FromSample<T>>::from_sample_(*v);
            pk[c.min(1)] = pk[c.min(1)].max(f.abs());
            let k = c.min(MAX_CHANNELS - 1);
            per[k] = per[k].max(f.abs());
            if let Some(m) = mon.get_mut(c) {
                *m = f;
            }
            if s.recording {
                s.rec.push(c, f);
            }
        }
        if monitoring {
            // every input channel, so a track can monitor input 3, 4...
            s.push_monitor(&mon[..fr.len().min(64)]);
        }
    }
    if chans == 1 {
        pk[1] = pk[0];
    }
    for (c, p) in per.iter().enumerate().take(chans.min(MAX_CHANNELS)) {
        if let Some(v) = s.in_peaks.get_mut(c) {
            *v = p.max(*v * 0.8);
        }
    }
    s.in_meter = [
        pk[0].max(s.in_meter[0] * 0.8),
        pk[1].max(s.in_meter[1] * 0.8),
    ];
    wake.store(true, Ordering::Relaxed);
}

impl Engine {
    /// Stop the audio streams first (no callback may run a plug-in any more), then drop every
    /// effect chain so plug-in instances terminate on this (the UI) thread.
    pub fn shutdown(&mut self) {
        self.out_stream = None;
        self.in_stream = None;
        self.extra_out_streams.clear();
        self.extra_in_streams.clear();
        self.lock().release_plugins();
    }

    /// Stop capturing and return the take. The input stays open; the app closes it when no
    /// track is armed or monitored any more.
    pub fn stop_recording(&mut self) -> Option<AudioData> {
        self.stop_recording_checked().and_then(|r| r.ok())
    }

    /// `stop_recording`, with a take too large to join in the memory left given back as it is
    /// (`Unjoined`: the app writes it to a file and says so, ISSUES #798).
    pub fn stop_recording_checked(&mut self) -> Option<Result<AudioData, Unjoined>> {
        let mut s = self.lock();
        if !s.recording {
            return None;
        }
        s.recording = false;
        let buf = std::mem::take(&mut s.rec);
        s.rec_overrun = buf.overrun;
        let rate = s.rec_rate;
        let (wait, out_rate) = (std::mem::take(&mut s.rec_wait), s.out_rate);
        let extra = s.extra_in.clone();
        // the take is joined outside the engine lock: the audio callbacks never wait on a copy of
        // a long recording (REVIEW item 183)
        drop(s);
        let fits = buf.clock_fits().to_vec();
        let mut rec = match buf.take() {
            Ok(rec) => rec,
            Err(mut kept) => {
                kept.rate = rate;
                kept.skip = if out_rate == 0 { 0 } else { (wait as f64 * rate as f64 / out_rate as f64).round() as usize };
                return if kept.frames() == 0 { None } else { Some(Err(kept)) };
            }
        };
        // the extra devices run on clocks of their own: their channels follow the main device's
        // clock (ISSUES #797), then any frame or two left over is cut or padded
        follow_clocks(&mut rec, &extra, &fits);
        even_out(&mut rec);
        cut_lead(&mut rec, wait, out_rate, rate);
        let d = AudioData { rate, ch: rec };
        if d.frames() == 0 { None } else { Some(Ok(d)) }
    }
}

#[cfg(test)]
mod multichannel_tests {
    use super::*;
    use cpal::{SampleFormat, SupportedBufferSize, SupportedStreamConfig, SupportedStreamConfigRange};

    fn range(ch: u16, lo: u32, hi: u32, f: SampleFormat) -> SupportedStreamConfigRange {
        SupportedStreamConfigRange::new(ch, lo, hi, SupportedBufferSize::Unknown, f)
    }

    /// A device that lists more channels than its default format opens with all of them, at
    /// the default rate; a list with nothing wider (Windows' shared mode) keeps the default.
    #[test]
    fn devices_open_with_every_channel_they_offer() {
        let def = SupportedStreamConfig::new(2, 48000, SupportedBufferSize::Unknown, SampleFormat::F32);
        let list = vec![
            range(2, 44100, 96000, SampleFormat::F32),
            range(8, 44100, 96000, SampleFormat::I32),
            range(8, 44100, 96000, SampleFormat::F32),
            range(18, 96000, 192000, SampleFormat::F32),
        ];
        let w = widest(def, list);
        assert_eq!(w.channels(), 8, "the widest layout at 48 kHz");
        assert_eq!(w.sample_rate(), 48000);
        assert_eq!(w.sample_format(), SampleFormat::F32, "the default's sample type wins a tie");
        let only = widest(def, vec![range(2, 48000, 48000, SampleFormat::F32)]);
        assert_eq!(only.channels(), 2);
        // an extra device must run at the main device's rate
        assert!(at_rate(vec![range(4, 44100, 44100, SampleFormat::F32)], 48000).is_none());
        assert_eq!(at_rate(vec![range(4, 44100, 48000, SampleFormat::I16)], 48000).map(|c| c.channels()), Some(4));
    }

    /// An extra output device plays the frames the main device left for its channels, whole
    /// frames in order, silent until a few buffers wait and when the ring runs dry; the ring
    /// never grows past its cap.
    #[test]
    fn an_extra_output_device_plays_its_channels_in_step() {
        let mut e = ExtraOut::new(2, 2, 48000);
        let mut out = [9.0f32; 2];
        e.pop_into(&mut out);
        assert_eq!(out, [0.0, 0.0], "silent before anything waits");
        for i in 0..1200 {
            let frame = [0.0, 0.0, i as f32, -(i as f32)];
            e.push(&frame[2..4], 4800);
        }
        e.pop_into(&mut out);
        assert_eq!(out, [0.0, -0.0], "the first frame, both channels, in order");
        e.pop_into(&mut out);
        assert_eq!(out, [1.0, -1.0]);
        for _ in 0..10_000 {
            e.push(&[0.5, 0.5], 4800);
        }
        assert!(e.waiting() <= 4800, "the ring keeps to its cap ({})", e.waiting());
    }

    /// On a real machine: how many channels each device opens with (default format vs the
    /// widest). Run by hand: `cargo test --target-dir ../AudioCraft-build/alt real_device_channels -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn real_device_channels() {
        use cpal::traits::{DeviceTrait, HostTrait};
        let host = cpal::default_host();
        for (kind, devs) in [("out", host.output_devices().map(|d| d.collect::<Vec<_>>())), ("in", host.input_devices().map(|d| d.collect::<Vec<_>>()))] {
            for d in devs.unwrap_or_default() {
                let def = if kind == "out" { d.default_output_config() } else { d.default_input_config() };
                let Ok(def) = def else { continue };
                let list: Vec<_> = if kind == "out" {
                    d.supported_output_configs().map(|l| l.collect()).unwrap_or_default()
                } else {
                    d.supported_input_configs().map(|l| l.collect()).unwrap_or_default()
                };
                let w = widest(def, list.clone());
                println!("{kind} {:50} default {} ch, opens {} ch @ {} Hz ({} layouts listed)", dev_name(&d), def.channels(), w.channels(), w.sample_rate(), list.len());
            }
        }
    }

    /// On a real machine: the default output joined by a second device gives four outputs, and
    /// the second device really plays (its ring is drained, not left full). Run by hand with a
    /// device name: `AUDIOCRAFT_EXTRA_OUT="Voicemeeter In 1 (VB-Audio Voicemeeter VAIO)" cargo test
    /// --target-dir ../AudioCraft-build/alt real_extra_output -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn real_extra_output() {
        let Ok(name) = std::env::var("AUDIOCRAFT_EXTRA_OUT") else {
            println!("set AUDIOCRAFT_EXTRA_OUT to a device name");
            return;
        };
        let mut e = Engine::new();
        e.extra_outs = vec![name.clone()];
        e.start_output().expect("the main output opens");
        println!("main {:?}, notes {:?}", e.out_device_name, e.extra_note());
        let total = e.lock().out_channels;
        let main = e.lock().main_out;
        println!("outputs: {total} ({main} on the main device)");
        assert!(total > main, "the extra device added outputs");
        std::thread::sleep(Duration::from_millis(1500));
        let s = e.lock();
        let x = &s.extra_out[0];
        println!("extra device: first {}, {} ch, {} frames waiting, primed {}", x.first, x.chans, x.waiting(), x.primed);
        assert!(x.primed, "the extra device started playing");
        assert!(x.waiting() < s.out_rate as usize / 4, "the extra device keeps draining its ring");
    }

    /// On a real machine: a second input device adds its inputs to a take, every channel as
    /// long as the first. `AUDIOCRAFT_EXTRA_IN="<device>" cargo test --target-dir ../AudioCraft-build/alt
    /// real_extra_input -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn real_extra_input() {
        let Ok(name) = std::env::var("AUDIOCRAFT_EXTRA_IN") else {
            println!("set AUDIOCRAFT_EXTRA_IN to a device name");
            return;
        };
        let mut e = Engine::new();
        e.extra_ins = vec![name.clone()];
        e.open_input().expect("the main input opens");
        let n = e.lock().in_channels;
        println!("main input {:?}: {n} inputs in all, notes {:?}", e.in_device_name, e.extra_note());
        {
            let mut s = e.lock();
            s.rec = RecBuf::new(n, 48000).expect("memory for a take");
            s.recording = true;
        }
        std::thread::sleep(Duration::from_millis(1000));
        let take = e.stop_recording().expect("a take");
        println!("take: {} channels, {} frames", take.ch.len(), take.frames());
        assert!(take.ch.len() == n && n > 1);
        assert!(take.ch.iter().all(|c| c.len() == take.ch[0].len()));
    }

    #[test]
    fn effects_are_flushed_outside_the_engine_lock() {
        // ISSUES.md #2: the slow part of a flush runs with the engine's lock free, on the
        // chains themselves, and they are back (with playback) afterwards
        let e = Engine::new();
        let rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Delay { time_ms: 100.0, feedback: 0.5, mix: 0.5 })];
        {
            let mut s = e.lock();
            s.set_rack(&rack, 0.0, 0.0, 1.0, true);
            s.playing = true;
        }
        let had = e.lock().rack.is_empty();
        assert!(!had, "the rack is built");
        let mut ran = false;
        e.flush_outside(
            |r, _| {
                ran = true;
                assert!(!r.is_empty(), "the real rack is flushed");
                let s = e.shared.try_lock().expect("the lock is free while flushing");
                assert!(!s.playing, "paused meanwhile");
            },
            |_| {},
        );
        assert!(ran);
        let s = e.lock();
        assert!(!s.rack.is_empty(), "the rack is put back");
        assert!(s.playing, "and playback goes on");
        drop(s);
        e.flush_effects();
        assert!(!e.lock().rack.is_empty());
    }

    /// ISSUES #375: a probe that ended without an answer is asked again (a few times), not
    /// waited on for the rest of the session with the inputs left at 2.
    #[test]
    fn issue375_a_probe_without_an_answer_is_asked_again() {
        let mut e = Engine::new();
        for k in 1..=3u8 {
            let (tx, rx) = std::sync::mpsc::channel::<usize>();
            drop(tx); // the probe ended without an answer
            e.in_probe = Some(rx);
            assert!(e.take_probe_answer(), "this frame still counts as waiting");
            assert!(e.in_probe.is_none(), "not waited on any more: asked again");
            assert_eq!(e.probe_tries, k);
        }
        assert_eq!(e.in_known, 2, "after three tries two inputs are assumed");
        // an answer is taken
        let mut e = Engine::new();
        let (tx, rx) = std::sync::mpsc::channel::<usize>();
        tx.send(8).unwrap();
        e.in_probe = Some(rx);
        e.take_probe_answer();
        assert_eq!(e.in_known, 8);
        assert!(!e.take_probe_answer(), "nothing awaited");
    }

    #[test]
    fn an_input_block_never_waits_long_and_the_take_keeps_its_timing() {
        // ISSUES.md #2: an input block whose lock is held too long is given up on in about the
        // block's time; with no room left to keep it, the next block writes it into the take as
        // silence (the ring here holds 100 frames, the block is 480)
        let blk = |n: usize, v: f32| vec![v; n * 2];
        let m = Mutex::new(Shared::new());
        {
            let mut s = m.lock().unwrap();
            s.rec = RecBuf::new(2, 48000).expect("a take");
            s.recording = true;
        }
        let mut owed = InputState::with_room(2, 100);
        // the input has had the lock once while this take records
        drop(lock_for_input(&m, &blk(0, 0.0), 2, 48000.0, 0, &mut owed, 0).expect("the lock"));
        let held = m.lock().unwrap();
        let t = Instant::now();
        assert!(lock_for_input(&m, &blk(480, 0.5), 2, 48000.0, 0, &mut owed, 0).is_none(), "given up on");
        assert!(t.elapsed() < Duration::from_millis(200), "waited {:?}", t.elapsed());
        assert_eq!(owed.owed.frames, 480);
        drop(held);
        {
            let mut s = lock_for_input(&m, &blk(480, 0.5), 2, 48000.0, 0, &mut owed, 0).expect("the lock");
            assert_eq!(owed.owed.frames, 0, "paid");
            for i in 0..10 {
                s.rec.push(0, 1.0 + i as f32);
                s.rec.push(1, -1.0);
            }
        }
        let mut s = m.lock().unwrap();
        assert!(s.rec.overrun, "the take says it lost samples");
        let ch = std::mem::take(&mut s.rec).take().expect("joined");
        assert_eq!(ch[0].len(), 490, "the missed block is silence, the timing kept");
        assert_eq!(ch[1].len(), 490);
        assert!(ch[0][..480].iter().all(|v| *v == 0.0));
        assert_eq!(ch[0][480], 1.0);
        // ISSUES #796: a block that fits the ring is kept and written in order, nothing lost
        s.rec = RecBuf::new(2, 48000).expect("a take");
        drop(s);
        let mut kept = InputState::with_room(2, 1000);
        drop(lock_for_input(&m, &blk(0, 0.0), 2, 48000.0, 0, &mut kept, 0).expect("the lock"));
        let held = m.lock().unwrap();
        let interleaved: Vec<f32> = (0..64).flat_map(|i| [i as f32, -(i as f32)]).collect();
        assert!(lock_for_input(&m, &interleaved, 2, 48000.0, 0, &mut kept, 0).is_none(), "given up on");
        assert_eq!(kept.owed.frames, 0, "kept, not owed");
        drop(held);
        drop(lock_for_input(&m, &blk(0, 0.0), 2, 48000.0, 0, &mut kept, 0).expect("the lock"));
        let mut s = m.lock().unwrap();
        assert!(!s.rec.overrun, "nothing lost");
        let ch = std::mem::take(&mut s.rec).take().expect("joined");
        assert_eq!(ch[0], (0..64).map(|i| i as f32).collect::<Vec<_>>(), "the kept block, in order");
        assert_eq!(ch[1], (0..64).map(|i| -(i as f32)).collect::<Vec<_>>(), "on its own channel");
        // not recording: nothing owed to a take
        s.recording = false;
        drop(s);
        let held = m.lock().unwrap();
        assert!(lock_for_input(&m, &blk(64, 0.5), 2, 48000.0, 0, &mut owed, 0).is_none());
        drop(held);
        assert!(lock_for_input(&m, &blk(64, 0.5), 2, 48000.0, 0, &mut owed, 0).is_some());
        assert_eq!(owed.owed.frames, 0);
    }

    /// ISSUES #797: a device's clock is fitted to the least late block of each window, so a
    /// burst of late blocks (a thread starting, a busy moment) leaves the rate where it is; a fit
    /// of every block was 2 ppm off. 10 s of a 192 kHz device 100 ppm fast in 64-frame blocks,
    /// its first 200 blocks 5 ms late and every 7th block a little late.
    #[test]
    fn a_device_clock_fit_ignores_late_blocks() {
        let rate = 192_000.0 * 1.0001;
        let mut f = ClockFit::default();
        let blocks = (10.0 * rate / 64.0) as usize;
        for k in 1..=blocks {
            let y = (k * 64) as f64;
            let mut t = y / rate;
            if k <= 200 {
                t += 0.005;
            }
            if k % 7 == 0 {
                t += 40e-6;
            }
            f.block(t, y, 192_000.0);
        }
        let (got, se) = f.rate().expect("a rate");
        let ppm = (got / rate - 1.0) * 1e6;
        assert!(ppm.abs() < 0.05, "{got} frames a second against {rate}: {ppm:.3} ppm (stderr {se:.2e})");
    }

    #[test]
    fn blocks_missed_before_record_never_start_the_take_with_silence() {
        // ISSUES.md #367: blocks missed while nothing records are not written into the take
        // that starts meanwhile (neither as silence nor as kept samples); blocks missed during a
        // take go into that take only
        let blk = |n: usize| vec![0.25f32; n * 2];
        for room in [100usize, 10_000] {
            let m = Mutex::new(Shared::new());
            let mut owed = InputState::with_room(2, room);
            drop(lock_for_input(&m, &blk(64), 2, 48000.0, 0, &mut owed, 0).expect("the lock"));
            let held = m.lock().unwrap();
            assert!(lock_for_input(&m, &blk(512), 2, 48000.0, 0, &mut owed, 0).is_none());
            drop(held);
            {
                let mut s = m.lock().unwrap();
                s.rec = RecBuf::new(2, 48000).expect("a take");
                s.recording = true;
            }
            drop(lock_for_input(&m, &blk(64), 2, 48000.0, 0, &mut owed, 0).expect("the lock"));
            assert_eq!(owed.owed.frames, 0);
            let mut s = m.lock().unwrap();
            let ch = std::mem::take(&mut s.rec).take().expect("joined");
            assert!(ch[0].is_empty(), "the take starts with real input, not {} frames from before it (room {room})", ch[0].len());
            assert!(!s.rec.overrun);
            // a miss during take A, then take B is recording: nothing goes into B
            s.rec = RecBuf::new(2, 48000).expect("take A");
            drop(s);
            drop(lock_for_input(&m, &blk(64), 2, 48000.0, 0, &mut owed, 0).expect("the lock"));
            let held = m.lock().unwrap();
            assert!(lock_for_input(&m, &blk(256), 2, 48000.0, 0, &mut owed, 0).is_none());
            drop(held);
            m.lock().unwrap().rec = RecBuf::new(2, 48000).expect("take B");
            drop(lock_for_input(&m, &blk(64), 2, 48000.0, 0, &mut owed, 0).expect("the lock"));
            let mut s = m.lock().unwrap();
            let ch = std::mem::take(&mut s.rec).take().expect("joined");
            assert!(ch[0].is_empty(), "take B gets nothing of take A's miss (room {room})");
        }
    }

    #[test]
    fn blocks_missed_while_stopped_never_skip_the_next_play() {
        // ISSUES.md #350: an output block given up on is made up for only in the same play run
        let mut s = Shared::new();
        s.out_rate = 48000;
        s.end = 100.0;
        // a hold while stopped, then Play from 1 s: the first block plays from 1 s
        let mark = s.run_mark();
        s.pos = 1.0;
        s.playing = true;
        s.catch_up(4800, mark);
        assert_eq!(s.pos, 1.0, "nothing skipped from the new start");
        // a hold while playing: the position moves on by the missed block
        let mark = s.run_mark();
        s.catch_up(4800, mark);
        assert!((s.pos - 1.1).abs() < 1e-9, "{}", s.pos);
        // a hold while the interface set a new position: nothing skipped from there
        let mark = s.run_mark();
        s.pos = 5.0;
        s.catch_up(4800, mark);
        assert_eq!(s.pos, 5.0);
    }

    #[test]
    fn a_take_fills_chunk_after_chunk_without_allocating() {
        // REVIEW item 1: the callback only takes chunks from the pool and pushes them into
        // lists with spare room; the samples come back in order across chunk boundaries
        let mut r = RecBuf::new(2, 48000).expect("a take");
        let caps: Vec<usize> = r.chans.iter().map(|c| c.chunks.capacity()).collect();
        let n = REC_CHUNK * 3 + 17;
        let (_, allocs) = crate::alloc_count::count(|| {
            for i in 0..n {
                r.push(0, i as f32);
                r.push(1, -(i as f32));
            }
        });
        assert_eq!(allocs, 0, "the pushes asked for memory (REVIEW item 178)");
        assert!(!r.overrun);
        assert_eq!(caps, r.chans.iter().map(|c| c.chunks.capacity()).collect::<Vec<_>>(), "no list grew");
        let ch = r.take().expect("joined");
        assert_eq!(ch[0].len(), n);
        assert_eq!(ch[0][REC_CHUNK], REC_CHUNK as f32, "in order across a chunk boundary");
        assert_eq!(ch[1][n - 1], -((n - 1) as f32));
    }

    #[test]
    fn a_take_whose_pool_ran_dry_keeps_its_timing() {
        // REVIEW item 182: what found no room is written as silence once a chunk is there, so
        // the take keeps its length and its channels stay aligned
        let mut r = RecBuf::new(2, 8000).expect("a take");
        let cap = REC_CHUNK * r.ahead;
        let n = cap + 1000;
        for i in 0..n {
            r.push(0, 1.0 + i as f32);
            r.push(1, 1.0);
        }
        assert!(r.overrun, "the pool ran dry");
        // a chunk arrives (the helper thread), then more input
        let want = r.chunks_wanted().max(2);
        r.give((0..want).filter_map(|_| RecBuf::chunk()).collect());
        for _ in 0..10 {
            r.push(0, 7.0);
            r.push(1, 7.0);
        }
        let ch = r.take().expect("joined");
        assert_eq!(ch[0].len(), n + 10, "the full length: the gap is silence");
        assert_eq!(ch[0].len(), ch[1].len(), "channels aligned");
        assert_eq!(ch[0][cap], 0.0, "silence where input was lost");
        assert_eq!(ch[0][n + 9], 7.0, "later input lands at its own time");
        // never refilled: the silence owed is added at the end
        let mut r = RecBuf::new(1, 8000).expect("a take");
        let cap = REC_CHUNK * r.ahead;
        for _ in 0..cap + 5 {
            r.push(0, 1.0);
        }
        assert_eq!(r.take().expect("joined")[0].len(), cap + 5);
    }

    #[test]
    fn owed_silence_is_paid_a_chunk_at_a_time_on_every_channel() {
        // REVIEW item 268: after a gap, each push pays at most one chunk of silence (no long
        // loop in the callback), and every channel gets its share of the pool
        let mut r = RecBuf::new(4, 8000).expect("a take");
        let cap = REC_CHUNK * r.ahead;
        for i in 0..cap + 10 * REC_CHUNK {
            for c in 0..4 {
                r.push(c, (i % 7) as f32);
            }
        }
        assert!(r.overrun);
        let want = r.chunks_wanted();
        r.give((0..want).filter_map(|_| RecBuf::chunk()).collect());
        for _ in 0..50 {
            for c in 0..4 {
                r.push(c, 1.0);
            }
        }
        let ch = r.take().expect("joined");
        let n = cap + 10 * REC_CHUNK + 50;
        assert!(ch.iter().all(|c| c.len() == n), "every channel at full length: {:?}", ch.iter().map(|c| c.len()).collect::<Vec<_>>());
    }

    #[test]
    fn the_pool_stays_under_its_byte_cap_and_two_fillers_never_double_it() {
        // REVIEW item 269
        let r = RecBuf::new(64, 192_000).expect("a take");
        assert!(r.pool.len() * REC_CHUNK * 4 <= RecBuf::POOL_BYTES + 64 * 2 * REC_CHUNK * 4);
        let mut r = RecBuf::new(2, 8000).expect("a take");
        let full = r.pool.len();
        r.give((0..10).filter_map(|_| RecBuf::chunk()).collect());
        assert_eq!(r.pool.len(), full, "a second filler never grows it past its size");
    }

    /// A take from several devices comes out with every channel as long as the first.
    #[test]
    fn a_multi_device_take_has_even_channels() {
        let mut rec = vec![vec![0.1; 100], vec![0.2; 100], vec![0.3; 97], vec![0.4; 104]];
        even_out(&mut rec);
        assert!(rec.iter().all(|c| c.len() == 100));
        assert_eq!(rec[2][99], 0.0, "a short channel is padded with silence");
    }

    /// REVIEW item 45: a 1 kHz input at 44.1 kHz heard through a 48 kHz output is still 1 kHz,
    /// with no gaps.
    #[test]
    fn monitoring_follows_the_input_rate() {
        let mut s = Shared::new();
        s.rec_rate = 44100;
        s.out_rate = 48000;
        s.mon_stride = 1;
        s.monitors = vec![Monitor { chans: [0, 0], gain: 1.0, pan: 0.0 }];
        let mut fed = 0usize;
        let mut heard: Vec<f32> = vec![];
        for _ in 0..240 {
            // the input callback's share of a 256-frame output block
            let want = ((heard.len() + 256) as f64 * 44100.0 / 48000.0) as usize + 8;
            while fed < want {
                s.mon_ring.push_back((fed as f32 * std::f32::consts::TAU * 1000.0 / 44100.0).sin());
                fed += 1;
            }
            s.scratch = vec![vec![0.0; 256], vec![0.0; 256]];
            s.mix_monitors(256);
            heard.extend_from_slice(&s.scratch[0]);
        }
        // skip the start, then count rising zero crossings over one second of output
        let part = &heard[4800..4800 + 48000];
        let ups = part.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        assert!((995..=1005).contains(&ups), "{ups} Hz");
        let biggest = part.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
        assert!(biggest < 0.2, "no gap or jump: {biggest}");
    }

    /// A monitored input channel the main input device doesn't have is silent, never another
    /// channel.
    #[test]
    fn monitoring_an_input_beyond_the_main_device_is_silent() {
        let mut s = Shared::new();
        s.scratch = vec![vec![0.0; 4], vec![0.0; 4]];
        s.mon_stride = 2;
        for _ in 0..4 {
            s.mon_ring.push_back(0.5);
            s.mon_ring.push_back(0.25);
        }
        s.monitors = vec![Monitor { chans: [5, 5], gain: 1.0, pan: 0.0 }];
        s.mix_monitors(4);
        assert!(s.scratch[0].iter().chain(s.scratch[1].iter()).all(|v| *v == 0.0), "input 6 is not on this device: silence");
    }
}

#[cfg(test)]
mod preview_tests {
    use super::*;
    use crate::dsp::{Effect, EffectSlot};

    /// Input monitoring goes on under a Files preview (the preview path returned before the
    /// monitors were mixed), and the preview leaves the editor's level meters alone.
    #[test]
    fn a_preview_keeps_monitoring_and_leaves_the_meters() {
        let mut s = Shared::new();
        s.out_rate = 48000;
        s.mon_stride = 2;
        for _ in 0..256 {
            s.mon_ring.push_back(0.25);
            s.mon_ring.push_back(0.25);
        }
        s.monitors = vec![Monitor { chans: [0, 1], gain: 1.0, pan: 0.0 }];
        let d = AudioData { rate: 48000, ch: vec![vec![0.5; 48000]] };
        s.files_preview = Some(FilePreview::new(Arc::new(d), false));
        s.render(256);
        assert!(s.files_preview.is_some(), "the preview plays");
        assert!(s.mon_ring.len() < 512, "the monitored input was mixed in");
        assert!(peak_of(&s, 256) > 0.6, "preview and input together");
        assert_eq!(s.meter, [0.0, 0.0], "the editor's meters are not the preview's");
    }

    /// A scrub that takes over a preview starts from silence: the preview's block was left in
    /// the output and played once more.
    #[test]
    fn a_scrub_taking_over_a_preview_does_not_replay_it() {
        let mut s = Shared::new();
        s.out_rate = 48000;
        let d = AudioData { rate: 48000, ch: vec![vec![0.5; 48000]] };
        s.files_preview = Some(FilePreview::new(Arc::new(d), false));
        s.scrub = Some(1.0);
        s.render(256);
        assert!(s.files_preview.is_none(), "the scrub took over");
        assert_eq!(peak_of(&s, 256), 0.0, "nothing of the preview is heard");
    }

    /// With between half a sample and one sample left, the frame count rounded down to 0: the
    /// position never moved, and the preview (or the transport) played silence forever.
    #[test]
    fn playback_ends_with_under_a_sample_left() {
        let mut s = Shared::new();
        s.out_rate = 48000;
        let dt = 1.0 / 48000.0;
        let d = Arc::new(AudioData { rate: 48000, ch: vec![vec![0.5; 4800]] });
        let mut p = FilePreview::new(d.clone(), false);
        p.pos = p.end - 0.7 * dt;
        s.files_preview = Some(p);
        s.render(256);
        assert!(s.files_preview.is_none(), "the preview ended");
        // the transport
        s.source = Source::File(d.clone());
        s.end = d.duration();
        s.pos = s.end - 0.7 * dt;
        s.playing = true;
        s.render(256);
        assert!(!s.playing, "playback stopped at the end");
        assert_eq!(frames_left(1.0, 1.0 - 0.7 * dt, dt), 1);
        assert_eq!(frames_left(1.0, 1.0 - 256.0 * dt, dt), 256, "a hair of rounding is not a frame");
        assert_eq!(frames_left(1.0, 1.0, dt), 0);
    }

    /// A Files preview that ends exactly on a block's end keeps that last block: it was
    /// reported as silent and replaced by the normal render.
    #[test]
    fn a_preview_ending_on_a_block_boundary_keeps_its_last_block() {
        let mut s = Shared::new();
        // exactly two blocks of 256 frames
        // a power-of-two rate: the block times add up exactly, so the end falls on the boundary
        s.out_rate = 32768;
        let d = AudioData { rate: 32768, ch: vec![vec![0.5; 512]] };
        s.files_preview = Some(FilePreview::new(Arc::new(d), false));
        s.render(256);
        assert!(peak_of(&s, 256) > 0.1, "the first block sounds");
        s.render(256);
        assert!(peak_of(&s, 256) > 0.1, "the last block sounds too");
        assert!(s.files_preview.is_none(), "the preview has ended");
    }

    /// A device with more than MAX_CHANNELS outputs (MADI, Dante) made the output callback's
    /// `clamp(chans, MAX_CHANNELS)` panic on the audio thread.
    #[test]
    fn the_output_count_never_passes_max_channels() {
        assert_eq!(out_total(2, 2), 2);
        assert_eq!(out_total(6, 2), 6, "extra devices' outputs count");
        assert_eq!(out_total(2, 128), MAX_CHANNELS);
        assert_eq!(out_total(200, 2), MAX_CHANNELS);
        assert_eq!(out_total(0, 0), 1);
    }

    fn peak_of(s: &Shared, n: usize) -> f32 {
        s.scratch.iter().flat_map(|c| c.iter().take(n)).fold(0.0f32, |m, v| m.max(v.abs()))
    }

    /// The effect dialog's preview follows its settings while it plays: a changed setting reaches
    /// the running chain at once (it is updated in place on the UI thread, never built in the
    /// audio callback), and the sound changes with it.
    #[test]
    fn an_effect_preview_follows_every_change_live() {
        let mut s = Shared::new();
        s.out_rate = 48000;
        let tone: Vec<f32> = (0..48000).map(|i| 0.25 * (i as f32 * 0.05).sin()).collect();
        let data = std::sync::Arc::new(crate::audio::AudioData { rate: 48000, ch: vec![tone.clone(), tone] });
        s.end = data.duration();
        s.source = Source::File(data);
        s.playing = true;
        let amp = |db: f32| vec![EffectSlot::new(Effect::Amplify { gain_db: db })];
        s.set_preview(Some(amp(0.0)));
        s.render(2048);
        let loud = peak_of(&s, 2048);
        // a slider moved while playing: heard in the very next block (its second half: the gain
        // glides there over a few milliseconds instead of jumping with a click)
        let late = |s: &Shared| s.scratch.iter().flat_map(|c| c[1024..2048].iter()).fold(0.0f32, |m, v| m.max(v.abs()));
        s.set_preview(Some(amp(-12.0)));
        s.render(2048);
        let quiet = late(&s);
        assert!(loud > 0.2, "the preview plays ({loud})");
        assert!(quiet < loud * 0.4, "the change is heard in the next block: {loud} -> {quiet}");
        s.set_preview(Some(amp(6.0)));
        s.render(2048);
        assert!(late(&s) > loud * 1.5, "and again (not only the first change)");
        // a built-in effect that runs as a plug-in previews and changes too
        let entry = crate::plugins::builtin_list().into_iter().find(|e| e.id == "craft:pitch_shifter").expect("the Pitch Shifter");
        let mut e = crate::plugins::effect_for(&entry);
        s.set_preview(Some(vec![EffectSlot::new(e.clone())]));
        s.render(2048);
        assert!(s.preview_chain.is_some(), "its chain is built (on this thread)");
        if let Effect::Plugin { params, .. } = &mut e
            && let Some(p) = params.first_mut() {
                p.1 += 0.25;
            }
        s.set_preview(Some(vec![EffectSlot::new(e.clone())]));
        assert_eq!(s.preview_chain.as_ref().map(|c| c.0.clone()), Some(vec![EffectSlot::new(e)]), "the changed setting reached the running chain");
        s.render(2048);
        assert!(s.scratch.iter().flat_map(|c| c.iter()).all(|v| v.is_finite()));
        s.set_preview(None);
        assert!(s.preview_chain.is_none());
    }
}

#[cfg(test)]
mod live_diag {
    use super::*;
    use crate::dsp::{Effect, EffectSlot};

    fn zc_freq(x: &[f32], rate: f32) -> f32 {
        let n = x.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count();
        n as f32 / 2.0 / (x.len() as f32 / rate)
    }

    fn run(s: &mut Shared, blocks: usize) -> Vec<f32> {
        let mut out = Vec::new();
        for _ in 0..blocks {
            s.render(512);
            out.extend_from_slice(&s.scratch[0][..512]);
        }
        out
    }

    #[test]
    #[ignore]
    fn live_param_change_diagnostic() {
        let entry = crate::plugins::builtin_list().into_iter().find(|e| e.id == "craft:pitch_shifter").unwrap();
        let e0 = crate::plugins::effect_for(&entry);
        println!("params: {:?}", if let Effect::Plugin { params, .. } = &e0 { params.clone() } else { vec![] });
        let mk = |semis: f32| {
            let mut e = e0.clone();
            if let Effect::Plugin { params, .. } = &mut e {
                for p in params.iter_mut() {
                    if p.0.contains("semi") || p.0.contains("pitch") || p.0.contains("shift") {
                        p.1 = semis;
                    }
                }
            }
            vec![EffectSlot::new(e)]
        };
        let new_shared = || {
            let mut s = Shared::new();
            s.out_rate = 48000;
            let tone: Vec<f32> = (0..48000 * 4).map(|i| 0.3 * (std::f32::consts::TAU * 440.0 * i as f32 / 48000.0).sin()).collect();
            let data = std::sync::Arc::new(crate::audio::AudioData { rate: 48000, ch: vec![tone.clone(), tone] });
            s.end = data.duration();
            s.source = Source::File(data);
            s.playing = true;
            s
        };
        let mut a = new_shared();
        a.set_preview(Some(mk(0.0)));
        let x0 = run(&mut a, 40);
        a.set_preview(Some(mk(12.0)));
        let _ = run(&mut a, 20);
        let x1 = run(&mut a, 40);
        let mut b = new_shared();
        b.set_preview(Some(mk(12.0)));
        let _ = run(&mut b, 60);
        let y = run(&mut b, 40);
        println!("before {:.0} Hz, in place after change {:.0} Hz, fresh chain {:.0} Hz", zc_freq(&x0[4096..], 48000.0), zc_freq(&x1, 48000.0), zc_freq(&y, 48000.0));
    }
}
