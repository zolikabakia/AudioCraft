//! Spreading offline work (resampling, time stretch) over the processor's cores with the
//! standard library alone: `map` runs a function for every index on a few scoped threads and
//! keeps the results in order.

use std::sync::atomic::{AtomicUsize, Ordering};

/// The most threads offline work may use (Preferences > Effects): 0 every core, 1 one core.
static LIMIT: AtomicUsize = AtomicUsize::new(0);

/// Use several cores or one (`on`), and at most `max` of them (0: every core).
pub fn set_limit(on: bool, max: u32) {
    LIMIT.store(if on { max as usize } else { 1 }, Ordering::Relaxed);
}

/// The cores the system offers.
pub fn cores() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).max(1)
}

/// How many threads offline work uses: the cores the system offers, at most 32, and no more
/// than the preferences allow.
pub fn threads() -> usize {
    let all = cores().min(32);
    match LIMIT.load(Ordering::Relaxed) {
        0 => all,
        n => n.min(all).max(1),
    }
}

/// `f(i)` for every `i` in `0..n`, in order, worked on by up to [`threads`] threads, each given
/// a contiguous run of indices and its own `init()` state (an FFT plan, a scratch buffer).
pub fn map<S, R, I, F>(n: usize, init: I, f: F) -> Vec<R>
where
    R: Send,
    I: Fn() -> S + Sync,
    F: Fn(&mut S, usize) -> R + Sync,
{
    map_min(n, 1, init, f)
}

/// [`map`] with at least `min_each` indices per thread: for many small jobs (a stretch's frames)
/// starting a thread costs more than a couple of them (it does more on Linux than on Windows).
pub fn map_min<S, R, I, F>(n: usize, min_each: usize, init: I, f: F) -> Vec<R>
where
    R: Send,
    I: Fn() -> S + Sync,
    F: Fn(&mut S, usize) -> R + Sync,
{
    let t = threads().min((n / min_each.max(1)).max(1));
    if t <= 1 || n < 2 {
        let mut s = init();
        return (0..n).map(|i| f(&mut s, i)).collect();
    }
    let per = n.div_ceil(t);
    let mut parts: Vec<Vec<R>> = Vec::with_capacity(t);
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..t)
            .map(|k| {
                let (init, f) = (&init, &f);
                scope.spawn(move || {
                    let mut s = init();
                    (k * per..((k + 1) * per).min(n)).map(|i| f(&mut s, i)).collect::<Vec<R>>()
                })
            })
            .collect();
        // every worker is waited for; a worker that panicked hands its panic to the caller, as
        // with one thread, rather than a shorter result that fails far from the cause (REVIEW 58)
        let mut failed = None;
        for h in handles {
            match h.join() {
                Ok(p) => parts.push(p),
                Err(e) => failed = failed.or(Some(e)),
            }
        }
        if let Some(e) = failed {
            std::panic::resume_unwind(e);
        }
    });
    parts.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn map_min_keeps_the_order_whatever_the_share_per_thread() {
        for (n, each) in [(0usize, 8usize), (5, 8), (64, 8), (257, 8), (1000, 300)] {
            let v = super::map_min(n, each, || (), |_, i| i + 1);
            assert_eq!(v, (1..=n).collect::<Vec<_>>(), "{n} jobs, {each} each");
        }
    }

    #[test]
    fn map_keeps_the_order_and_covers_every_index() {
        for n in [0usize, 1, 7, 1000] {
            let v = super::map(n, || 0u32, |c, i| {
                *c += 1;
                i * 2
            });
            assert_eq!(v, (0..n).map(|i| i * 2).collect::<Vec<_>>());
        }
    }
}
