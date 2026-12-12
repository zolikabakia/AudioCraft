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

#[cfg(test)]
thread_local! {
    /// Tests: this thread's thread starts are refused, as a system out of threads refuses them.
    static REFUSE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// For tests: refuse (or allow again) the thread starts made from this thread through
/// [`spawn`] and [`spawn_scoped`].
#[cfg(test)]
pub fn refuse_threads(on: bool) {
    REFUSE.with(|r| r.set(on));
}

fn refused() -> Option<std::io::Error> {
    #[cfg(test)]
    if REFUSE.with(|r| r.get()) {
        return Some(std::io::Error::other("no thread could be started (test)"));
    }
    None
}

/// Start a named thread. A system that refuses one (out of threads or memory) gives an error,
/// never a panic as `std::thread::spawn` does (AGENTS.md: never crash; ISSUES #413, #525, #563).
pub fn spawn<F, T>(name: &str, f: F) -> std::io::Result<std::thread::JoinHandle<T>>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    if let Some(e) = refused() {
        return Err(e);
    }
    std::thread::Builder::new().name(name.into()).spawn(f)
}

/// [`spawn`] inside a `std::thread::scope`.
pub fn spawn_scoped<'scope, 'env, F, T>(scope: &'scope std::thread::Scope<'scope, 'env>, f: F) -> std::io::Result<std::thread::ScopedJoinHandle<'scope, T>>
where
    F: FnOnce() -> T + Send + 'scope,
    T: Send + 'scope,
{
    if let Some(e) = refused() {
        return Err(e);
    }
    std::thread::Builder::new().spawn_scoped(scope, f)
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
    let part = |k: usize| {
        let mut s = init();
        (k * per..((k + 1) * per).min(n)).map(|i| f(&mut s, i)).collect::<Vec<R>>()
    };
    std::thread::scope(|scope| {
        // a part whose thread the system refuses is worked on here, after the others started
        // (ISSUES #594: `scope.spawn` panicked)
        let jobs: Vec<_> = (0..t)
            .map(|k| {
                let part = &part;
                spawn_scoped(scope, move || part(k)).map_err(|_| k)
            })
            .collect();
        // every worker is waited for; a worker that panicked hands its panic to the caller, as
        // with one thread, rather than a shorter result that fails far from the cause (REVIEW 58)
        let mut failed = None;
        for j in jobs {
            match j {
                Ok(h) => match h.join() {
                    Ok(p) => parts.push(p),
                    Err(e) => failed = failed.or(Some(e)),
                },
                Err(k) => parts.push(part(k)),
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

    /// ISSUES #594: with no thread to be had, every part is worked on by the calling thread:
    /// the same result, no panic.
    #[test]
    fn issue594_map_works_when_no_thread_starts() {
        super::refuse_threads(true);
        let v = super::map_min(1000, 1, || (), |_, i| i * 3);
        super::refuse_threads(false);
        assert_eq!(v, (0..1000).map(|i| i * 3).collect::<Vec<_>>());
        super::refuse_threads(true);
        assert!(super::spawn("x", || ()).is_err(), "the helper says so");
        super::refuse_threads(false);
        assert!(super::spawn("x", || 1).expect("a thread").join().ok() == Some(1));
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
