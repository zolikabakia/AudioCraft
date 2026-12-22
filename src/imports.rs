//! Background media imports. Decoding and peak-pyramid construction can take seconds for a
//! long recording, so neither is allowed to hold up the interface thread.

use crate::audio::{self, AudioData, Peaks};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};

pub struct PreparedImport {
    pub data: AudioData,
    pub bits: u16,
    pub float: bool,
    pub peaks: Peaks,
    /// Only part of the file could be read (why; `LoadedFile::partial`).
    pub partial: Option<String>,
}

/// How many files decode at the same time.
pub const MAX_DECODES: usize = 2;

static DECODING: (std::sync::Mutex<usize>, std::sync::Condvar) = (std::sync::Mutex::new(0), std::sync::Condvar::new());

/// One of the `MAX_DECODES` places to decode in; waits for one, gives it back when dropped.
pub struct DecodeSlot;

impl DecodeSlot {
    pub fn take() -> DecodeSlot {
        let (m, cv) = &DECODING;
        let mut n = crate::console::lock(m);
        while *n >= MAX_DECODES {
            n = cv.wait(n).unwrap_or_else(|e| e.into_inner());
        }
        *n += 1;
        DecodeSlot
    }
}

impl Drop for DecodeSlot {
    fn drop(&mut self) {
        let (m, cv) = &DECODING;
        let mut n = crate::console::lock(m);
        *n = n.saturating_sub(1);
        cv.notify_one();
    }
}

pub struct ImportEvent {
    pub id: u64,
    pub path: PathBuf,
    pub result: Result<PreparedImport, String>,
    /// The file's disk identity (`library::file_id`), looked up here on the worker so opening a
    /// file on a slow share never waits on the interface thread (REVIEW item 283).
    pub disk_id: Option<crate::library::FileId>,
    /// A WAV's Broadcast Wave flag and LIST/INFO fields, read here on the worker (the
    /// interface thread read the whole file again for them; REVIEW item 14).
    pub wav_meta: Option<(bool, std::collections::BTreeMap<String, String>)>,
}

pub struct ImportQueue {
    tx: Sender<ImportEvent>,
    rx: Receiver<ImportEvent>,
    pending: HashMap<u64, PathBuf>,
    /// For tests: the events drained for each file (an import replaced by a relink leaves the
    /// pending list at once, so the tests count its event instead; ISSUES #776).
    #[cfg(test)]
    drained: HashMap<u64, usize>,
}

impl Default for ImportQueue {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx,
            rx,
            pending: HashMap::new(),
            #[cfg(test)]
            drained: HashMap::new(),
        }
    }
}

impl ImportQueue {
    pub fn is_pending(&self, id: u64) -> bool {
        self.pending.contains_key(&id)
    }

    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    pub fn start(&mut self, id: u64, path: PathBuf, ctx: Option<egui::Context>) {
        self.start_gated(id, path, ctx, None);
    }

    /// `start`, whose worker first waits for `gate` (tests: an import made to land after
    /// something else, ISSUES #776; None: at once).
    fn start_gated(&mut self, id: u64, path: PathBuf, ctx: Option<egui::Context>, gate: Option<mpsc::Receiver<()>>) {
        let saving = crate::prefs::save_peak_files();
        self.start_with(id, path.clone(), ctx, move || {
            if let Some(g) = gate {
                let _ = g.recv();
            }
            // the file as it is before the decode: an overview built for it is kept only if the
            // file is still that one afterwards (ISSUES #653); with overviews not saved, not
            // read for it at all (ISSUES #818)
            let before = if saving { crate::peakcache::stamp(&path) } else { None };
            let loaded = audio::load(&path)
                .map_err(|e| format!("Could not read {}: {e}", path.display()))?;
            // Peaks are much larger than a waveform pixel column and are built once, here,
            // rather than while the person is waiting for the first responsive frame.
            let peaks = crate::peakcache::peaks_for_since(&path, &loaded.data, before);
            Ok(PreparedImport {
                data: loaded.data,
                bits: loaded.bits,
                float: loaded.float,
                peaks,
                partial: loaded.partial,
            })
        });
    }

    /// A relink: `path` read for file `id` on a worker, refused when shorter than `need`
    /// seconds (the longest its clips reach), with its peaks built there too.
    pub fn start_relink(&mut self, id: u64, path: PathBuf, need: Option<f64>, ctx: Option<egui::Context>) {
        let saving = crate::prefs::save_peak_files();
        self.start_with(id, path.clone(), ctx, move || {
            let before = if saving { crate::peakcache::stamp(&path) } else { None };
            let loaded = audio::load(&path)
                .map_err(|e| format!("Could not read {}: {e}", path.display()))?;
            if let Some(need) = need
                && loaded.data.duration() + 0.01 < need {
                    return Err(format!(
                        "{} is {:.2} s long; its clips need {:.2} s",
                        path.display(),
                        loaded.data.duration(),
                        need
                    ));
                }
            let peaks = crate::peakcache::peaks_for_since(&path, &loaded.data, before);
            Ok(PreparedImport {
                data: loaded.data,
                bits: loaded.bits,
                float: loaded.float,
                peaks,
                partial: loaded.partial,
            })
        });
    }

    fn start_with(
        &mut self,
        id: u64,
        path: PathBuf,
        ctx: Option<egui::Context>,
        work: impl FnOnce() -> Result<PreparedImport, String> + Send + 'static,
    ) {
        let tx = self.tx.clone();
        self.pending.insert(id, path.clone());
        let (tx2, path2) = (tx.clone(), path.clone());
        // `Builder::spawn`: a refused thread is an error for this file, not a panic on the
        // interface thread (REVIEW item 237)
        let started = std::thread::Builder::new().name("import".into()).spawn(move || {
            // a few decode at once: each checks the free memory before it allocates, which
            // means something only when the others are not all allocating too (REVIEW 103)
            let slot = DecodeSlot::take();
            // a decoder that panics is reported, so the file never waits for ever (REVIEW 102)
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or_else(|_| {
                Err(format!("Reading {} stopped with an internal error.", path.display()))
            });
            drop(slot);
            // the identity and metadata reads are caught as well: a panic there ended the
            // worker before its event, and the file stayed "loading" for ever (ISSUES #410)
            let ok = result.is_ok();
            let (disk_id, wav_meta) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                #[cfg(test)]
                if path.file_name().is_some_and(|n| n == "ac-metadata-panics.wav") {
                    panic!("a metadata read failing on purpose");
                }
                let disk_id = crate::library::file_id(&path);
                let is_wav = path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("wav"));
                let wav_meta = (is_wav && ok).then(|| (crate::audio::has_bext(&path), crate::audio::read_wav_meta(&path)));
                (disk_id, wav_meta)
            }))
            .unwrap_or((None, None));
            // Closing a file before its import finishes is harmless: App drops stale events.
            let _ = tx.send(ImportEvent { id, path, result, disk_id, wav_meta });
            if let Some(ctx) = ctx {
                ctx.request_repaint();
            }
        });
        if let Err(e) = started {
            let result = Err(format!("Could not start reading {}: {e}", path2.display()));
            let _ = tx2.send(ImportEvent { id, path: path2, result, disk_id: None, wav_meta: None });
        }
    }

    /// For tests: `start`, held until `gate` gets a message (or is dropped).
    #[cfg(test)]
    pub fn start_after(&mut self, id: u64, path: PathBuf, gate: mpsc::Receiver<()>) {
        self.start_gated(id, path, None, Some(gate));
    }

    /// For tests: an import whose decoder panics (REVIEW item 102).
    #[cfg(test)]
    pub fn start_test(&mut self, id: u64, path: PathBuf) {
        self.start_with(id, path, None, || -> Result<PreparedImport, String> { panic!("decoder failed on purpose") });
    }

    pub fn drain(&mut self) -> Vec<ImportEvent> {
        let mut events = Vec::new();
        while let Ok(event) = self.rx.try_recv() {
            self.pending.remove(&event.id);
            #[cfg(test)]
            {
                *self.drained.entry(event.id).or_default() += 1;
            }
            events.push(event);
        }
        events
    }

    /// For tests: how many events have been drained for file `id`.
    #[cfg(test)]
    pub fn drained(&self, id: u64) -> usize {
        self.drained.get(&id).copied().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Barrier};
    use std::time::Duration;

    #[test]
    fn only_a_few_files_decode_at_once() {
        // REVIEW item 103: 12 imports, never more than MAX_DECODES loaders at the same time
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NOW: AtomicUsize = AtomicUsize::new(0);
        static MOST: AtomicUsize = AtomicUsize::new(0);
        let mut q = ImportQueue::default();
        for id in 0..12u64 {
            q.start_with(1000 + id, PathBuf::from(format!("f{id}.wav")), None, move || {
                let n = NOW.fetch_add(1, Ordering::SeqCst) + 1;
                MOST.fetch_max(n, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(15));
                NOW.fetch_sub(1, Ordering::SeqCst);
                let data = AudioData::new(8000, 1, 10);
                let peaks = Peaks::build(&data);
                Ok(PreparedImport { data, bits: 16, float: false, peaks, partial: None })
            });
        }
        let mut got = 0;
        let start = std::time::Instant::now();
        while got < 12 && start.elapsed() < Duration::from_secs(10) {
            got += q.drain().len();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(got, 12);
        assert!(MOST.load(Ordering::SeqCst) <= MAX_DECODES, "{} at once", MOST.load(Ordering::SeqCst));
    }

    #[test]
    fn worker_finishes_independently_and_peaks_are_ready() {
        let mut q = ImportQueue::default();
        let barrier = Arc::new(Barrier::new(2));
        let worker_barrier = barrier.clone();
        q.start_with(7, PathBuf::from("long.wav"), None, move || {
            worker_barrier.wait();
            let data = AudioData::new(48000, 2, 48000);
            let peaks = Peaks::build(&data);
            Ok(PreparedImport {
                data,
                bits: 32,
                float: true,
                peaks,
                partial: None,
            })
        });
        assert!(q.is_pending(7));
        assert!(
            q.drain().is_empty(),
            "the interface does not wait for decoding"
        );
        barrier.wait();
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        loop {
            let events = q.drain();
            if let Some(event) = events.into_iter().next() {
                let prepared = event.result.unwrap_or_else(|e| panic!("{e}"));
                assert_eq!(prepared.data.frames(), 48000);
                assert!(!prepared.peaks.is_empty());
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "worker did not finish"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(q.is_empty());
    }
}
