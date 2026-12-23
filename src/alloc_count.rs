//! Counts the memory allocations made on the calling thread, so a test (or `audiocraft
//! --stress`) can check that audio-thread code allocates nothing (REVIEW items 295, 293, 294).
//! It counts only while switched on: always in tests, from `enable` on in the stress mode, never
//! in normal use (then each allocation costs one load of a flag).

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(cfg!(test));

/// Count from now on (the stress mode).
pub fn enable() {
    ENABLED.store(true, Ordering::Relaxed);
}

struct Counting;

thread_local! {
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

thread_local! {
    /// This thread does the audio thread's work (a live pool's worker): its allocations count
    /// in `AUDIO_WORKERS` too (ISSUES #806).
    static AUDIO_WORKER: Cell<bool> = const { Cell::new(false) };
}

/// Allocations made on every thread marked with `mark_audio_worker`, together.
static AUDIO_WORKERS: AtomicUsize = AtomicUsize::new(0);

fn note() {
    if ENABLED.load(Ordering::Relaxed) {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        if AUDIO_WORKER.try_with(Cell::get).unwrap_or(false) {
            AUDIO_WORKERS.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// This thread does the audio thread's work while the mark lives: its allocations count in
/// `audio_workers` (the live pool's workers render tracks the audio thread waits for; counted
/// per thread only, the stress test and the tests saw none of them; ISSUES #806). Dropped, also
/// by a worker that fails, the thread no longer counts (ISSUES #824, #833).
pub struct AudioWorkerMark(());

impl AudioWorkerMark {
    #[allow(clippy::new_without_default)] // a mark is made on purpose, never by default
    pub fn new() -> AudioWorkerMark {
        let _ = AUDIO_WORKER.try_with(|c| c.set(true));
        AudioWorkerMark(())
    }
}

impl Drop for AudioWorkerMark {
    fn drop(&mut self) {
        let _ = AUDIO_WORKER.try_with(|c| c.set(false));
    }
}

/// Whether this thread is marked as doing the audio thread's work (see `AudioWorkerMark`).
pub fn is_audio_worker() -> bool {
    AUDIO_WORKER.try_with(Cell::get).unwrap_or(false)
}

/// Allocations, reallocations and frees made so far on the threads marked as audio workers.
pub fn audio_workers() -> usize {
    AUDIO_WORKERS.load(Ordering::Relaxed)
}

// SAFETY: every call is passed straight on to the system allocator; only a counter is added.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note();
        // SAFETY: the caller's contract is the system allocator's
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note();
        // SAFETY: as above
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note();
        // SAFETY: as above
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        note();
        // SAFETY: as above
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

/// Run `f` and count the allocations, reallocations and frees it made on this thread.
pub fn count<R>(f: impl FnOnce() -> R) -> (R, usize) {
    let before = COUNT.with(|c| c.get());
    let r = f();
    let after = COUNT.with(|c| c.get());
    (r, after - before)
}
