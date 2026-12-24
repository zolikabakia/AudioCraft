//! MIDI devices (ISSUES.md #324): the input and output chosen in Preferences > Audio Hardware,
//! opened through midir, and the MIDI In / MIDI Out lights in the status bar that flash when a
//! message comes in or goes out. The way ports are opened (each from one listing, so a port
//! plugged in or out meanwhile never shifts the numbers; messages handed over a channel; the
//! output on a thread of its own behind a fixed-size queue) comes from AbleCraft's
//! `midi_in.rs` and `midi_out.rs` (MIT, © 2026 AbleCraft contributors).
//!
//! Nothing is opened unless a device is chosen: on Windows a MIDI port opens for one program at a
//! time, so opening every port at start would take them from other programs. Tests and
//! `AUDIOCRAFT_NO_MIDI=1` never touch a device.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, OnceLock};

/// The choice that opens every MIDI input.
pub const ALL_INPUTS: &str = "*";

/// How long a light stays lit after a message (ms).
pub const LIT_MS: u64 = 150;

/// How many messages can wait for the output thread; more are dropped (never waits).
const QUEUE: usize = 1024;

/// When the last message came in and went out (ms after the first look at the clock, +1; 0:
/// none yet).
static IN_AT: AtomicU64 = AtomicU64::new(0);
static OUT_AT: AtomicU64 = AtomicU64::new(0);

/// Milliseconds since the first call, never 0.
pub fn now_ms() -> u64 {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64 + 1
}

/// Whether a light last lit at `at` is still lit at `now`.
pub fn lit(at: u64, now: u64) -> bool {
    at != 0 && now.saturating_sub(at) < LIT_MS
}

/// A message came in (any input callback).
pub fn note_in() {
    IN_AT.store(now_ms(), Ordering::Relaxed);
}

/// A message went out.
pub fn note_out() {
    OUT_AT.store(now_ms(), Ordering::Relaxed);
}

/// The two lights now: (in, out).
pub fn lights() -> (bool, bool) {
    let now = now_ms();
    (lit(IN_AT.load(Ordering::Relaxed), now), lit(OUT_AT.load(Ordering::Relaxed), now))
}

/// For tests: both lights out (they are the whole process's; ISSUES #869).
#[cfg(test)]
pub fn reset_lights() {
    IN_AT.store(0, Ordering::Relaxed);
    OUT_AT.store(0, Ordering::Relaxed);
}

/// MIDI devices are left alone in tests and with `AUDIOCRAFT_NO_MIDI=1`.
pub fn disabled() -> bool {
    cfg!(test) || std::env::var_os("AUDIOCRAFT_NO_MIDI").is_some()
}

/// The MIDI input ports there are, by name.
pub fn input_names() -> Vec<String> {
    if disabled() {
        return vec![];
    }
    match midir::MidiInput::new("AudioCraft") {
        Ok(m) => m.ports().iter().enumerate().map(|(k, p)| m.port_name(p).unwrap_or_else(|_| format!("MIDI In {}", k + 1))).collect(),
        Err(_) => vec![],
    }
}

/// The MIDI output ports there are, by name.
pub fn output_names() -> Vec<String> {
    if disabled() {
        return vec![];
    }
    match midir::MidiOutput::new("AudioCraft") {
        Ok(m) => m.ports().iter().enumerate().map(|(k, p)| m.port_name(p).unwrap_or_else(|_| format!("MIDI Out {}", k + 1))).collect(),
        Err(_) => vec![],
    }
}

/// Whether the input choice `choice` takes the port called `name`.
pub fn wants(choice: &str, name: &str) -> bool {
    choice == ALL_INPUTS || (!choice.is_empty() && choice == name)
}

/// Whether a message with this status byte lights MIDI In and wakes the window: everything but
/// the clock's ticks and active sensing, which come all the time (as AbleCraft's `wakes`).
pub fn shows(status: u8) -> bool {
    !matches!(status, 0xF8 | 0xFE)
}

/// The chosen MIDI inputs, open.
pub struct MidiIn {
    _conns: Vec<midir::MidiInputConnection<()>>,
    /// The ports that opened.
    pub ports: Vec<String>,
    /// Messages received (lit or not).
    pub count: Arc<AtomicU64>,
}

impl MidiIn {
    /// Opens the inputs `choice` names (one port by name, or every one); `wake` repaints the
    /// window for each message so the light shows at once.
    pub fn open(choice: &str, wake: Option<egui::Context>) -> MidiIn {
        let count = Arc::new(AtomicU64::new(0));
        let mut conns = vec![];
        let mut ports = vec![];
        if disabled() || choice.is_empty() {
            return MidiIn { _conns: conns, ports, count };
        }
        // the ports listed once, each connected from that list (AbleCraft)
        let list: Vec<(midir::MidiInputPort, String)> = match midir::MidiInput::new("AudioCraft") {
            Ok(m) => m
                .ports()
                .into_iter()
                .enumerate()
                .map(|(k, p)| {
                    let name = m.port_name(&p).unwrap_or_else(|_| format!("MIDI In {}", k + 1));
                    (p, name)
                })
                .collect(),
            Err(_) => vec![],
        };
        for (port, name) in list.into_iter().filter(|(_, n)| wants(choice, n)) {
            let Ok(mut inp) = midir::MidiInput::new("AudioCraft") else { continue };
            inp.ignore(midir::Ignore::SysexAndActiveSense);
            let (n, w) = (count.clone(), wake.clone());
            if let Ok(c) = inp.connect(
                &port,
                "audiocraft-in",
                move |_, msg, _| {
                    let Some(&status) = msg.first() else { return };
                    n.fetch_add(1, Ordering::Relaxed);
                    if shows(status) {
                        note_in();
                        if let Some(c) = &w {
                            c.request_repaint();
                            c.request_repaint_after(std::time::Duration::from_millis(LIT_MS + 10));
                        }
                    }
                },
                (),
            ) {
                conns.push(c);
                ports.push(name);
            }
        }
        MidiIn { _conns: conns, ports, count }
    }
}

/// The chosen MIDI output, open on a thread of its own: `send` hands a message over a queue of
/// fixed size and never waits. Dropped, it closes the port before it returns, or gives up after
/// half a second (see `close`).
pub struct MidiOut {
    tx: SyncSender<[u8; 3]>,
    /// The port's name.
    pub port: String,
    /// Set as it is dropped: the thread sends the closing messages and lets go of the port, also
    /// while a note's end (`send_later`) still holds a sender.
    closing: Arc<AtomicBool>,
    /// Says when the thread has let go of the port.
    ended: Option<Receiver<()>>,
}

impl MidiOut {
    /// Opens the output port called `name`; None when there is none of that name or it won't
    /// open (another program may hold it).
    pub fn open(name: &str) -> Option<MidiOut> {
        if disabled() || name.is_empty() {
            return None;
        }
        let out = midir::MidiOutput::new("AudioCraft").ok()?;
        let port = out.ports().into_iter().find(|p| out.port_name(p).ok().as_deref() == Some(name))?;
        let mut conn = out.connect(&port, "audiocraft-out").ok()?;
        MidiOut::with_sink(name, move |m| {
            let _ = conn.send(m);
        })
    }

    /// The output `name` writing each message to `sink` (the port's connection, which closes as
    /// the thread ends and drops it), on a thread of its own.
    pub(crate) fn with_sink(name: &str, mut sink: impl FnMut(&[u8]) + Send + 'static) -> Option<MidiOut> {
        let (tx, rx) = sync_channel::<[u8; 3]>(QUEUE);
        let closing = Arc::new(AtomicBool::new(false));
        let close = closing.clone();
        let (done, ended) = sync_channel::<()>(1);
        std::thread::Builder::new()
            .name("audiocraft-midi-out".into())
            .spawn(move || {
                // asleep until a message comes (closing sends one too; ISSUES #873)
                while let Ok(m) = rx.recv() {
                    if close.load(Ordering::SeqCst) {
                        break;
                    }
                    sink(&m[..msg_len(m[0])]);
                }
                // closing: no note left hanging, then the port let go
                for m in panic_messages() {
                    sink(&m);
                }
                drop(sink);
                let _ = done.send(());
            })
            .ok()?;
        Some(MidiOut { tx, port: name.to_string(), closing, ended: Some(ended) })
    }

    /// Send `m` after `wait` (a note's end), from a short thread of its own.
    pub fn send_later(&self, m: [u8; 3], wait: std::time::Duration) {
        let tx = self.tx.clone();
        let _ = std::thread::Builder::new().name("audiocraft-midi-later".into()).spawn(move || {
            std::thread::sleep(wait);
            if tx.try_send(m).is_ok() {
                note_out();
            }
        });
    }

    /// Send one message (dropped when the queue is full). True when it was queued.
    pub fn send(&self, m: [u8; 3]) -> bool {
        let ok = self.tx.try_send(m).is_ok();
        if ok {
            note_out();
        }
        ok
    }
}

impl MidiOut {
    /// Closes the port: its closing messages sent and the port let go, waited for half a second
    /// at most (a driver whose send hangs froze the interface; ISSUES #873). None when it is
    /// closed; else what says when the thread, left to end on its own, has let go of the port
    /// (opened again before that, the port was still held; ISSUES #879).
    pub fn close(mut self) -> Option<Receiver<()>> {
        self.finish()
    }

    /// `close`'s steps (also the drop's).
    fn finish(&mut self) -> Option<Receiver<()>> {
        self.closing.store(true, Ordering::SeqCst);
        // wakes the thread (a full queue keeps it busy: it sees the flag at the next message)
        let _ = self.tx.try_send([0, 0, 0]);
        let ended = self.ended.take()?;
        match ended.recv_timeout(std::time::Duration::from_millis(500)) {
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Some(ended),
            _ => None,
        }
    }
}

impl Drop for MidiOut {
    /// The port is closed before this returns (its closing messages sent): the same port opened
    /// again at once was still held, and on Windows a port opens for one program at a time
    /// (ISSUES #345); half a second at most (see `close`).
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

/// How many bytes a message with this status byte has (AbleCraft's `msg_len`).
pub fn msg_len(status: u8) -> usize {
    match status {
        0xF2 => 3,
        0xF1 | 0xF3 => 2,
        0xF0..=0xFF => 1,
        _ if matches!(status & 0xF0, 0xC0 | 0xD0) => 2,
        _ => 3,
    }
}

/// A note as MIDI bytes on channel `ch` (0..15): note on with its velocity (never 0), or off.
pub fn note_msg(ch: u8, on: bool, pitch: u8, vel: u8) -> [u8; 3] {
    if on { [0x90 | (ch & 0x0F), pitch & 0x7F, vel.clamp(1, 127)] } else { [0x80 | (ch & 0x0F), pitch & 0x7F, 0] }
}

/// All Notes Off and the sustain pedal up on every channel.
fn panic_messages() -> Vec<[u8; 3]> {
    (0..16u8).flat_map(|ch| [[0xB0 | ch, 64, 0], [0xB0 | ch, 123, 0]]).collect()
}
