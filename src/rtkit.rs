//! Real-time priority for the track pool's workers through rtkit, the desktop's real-time broker,
//! for users who may not ask the scheduler themselves (ISSUES #831, #837, #844). D-Bus is spoken
//! in pure Rust by zbus (already part of the Linux build through accesskit), so no C library is
//! linked and the program starts without one.
//!
//! rtkit grants the real-time class only under a limit on how long a real-time thread may run
//! without sleeping (`RLIMIT_RTTIME`). Past the soft limit the system sends SIGXCPU to that thread,
//! past the hard one SIGKILL. So the soft limit is half the hard one (`session::rttime_limits`),
//! set again before every grant (each SIGXCPU raises it by a second, past the hard limit), and
//! SIGXCPU puts the workers back in the normal class: the program is never ended for running
//! late. A worker under the limit also sleeps briefly now and then (`session::Rest`).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering::SeqCst};
use std::time::{Duration, Instant};

/// rtkit as found: its proxy, the priority asked for and its limit on running without a sleep
/// (µs). None: missing or unusable; not asked again.
struct RtKit {
    proxy: zbus::blocking::Proxy<'static>,
    priority: u32,
    max_rttime: u64,
}

static RTKIT: OnceLock<Option<RtKit>> = OnceLock::new();

/// After a refusal (rtkit allows a few requests a burst) or a demotion (a worker ran past the
/// soft limit), no worker asks for this long; then they ask again.
const PAUSE: Duration = Duration::from_secs(30);

/// When rtkit last refused, and when SIGXCPU last demoted the workers (ms since `clock`'s start,
/// plus one; 0: never).
static REFUSED_AT: AtomicU64 = AtomicU64::new(0);
static DEMOTED_AT: AtomicU64 = AtomicU64::new(0);

/// The workers made real-time, by thread id (0: a free place): SIGXCPU demotes them all.
static WORKERS: [AtomicI32; 64] = [const { AtomicI32::new(0) }; 64];

/// Milliseconds since the first look, plus one (never 0). Only an atomic load and a clock read:
/// safe in the signal handler.
fn clock() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get().map_or(0, |s| s.elapsed().as_millis() as u64) + 1
}

/// Whether `at` (a `clock` time; 0: never) is within the last `PAUSE`.
fn recent(at: u64) -> bool {
    at != 0 && clock().saturating_sub(at) < PAUSE.as_millis() as u64
}

/// A worker made real-time through rtkit; dropped as the worker ends, it leaves `WORKERS`.
pub(crate) struct Granted(usize);

impl Drop for Granted {
    fn drop(&mut self) {
        WORKERS[self.0].store(0, SeqCst);
    }
}

/// This thread in the real-time class through rtkit; None when rtkit is missing, refused it, or
/// refused or demoted a worker within the last `PAUSE`. Every error is ignored: the worker then
/// runs as it was.
pub(crate) fn make_realtime() -> Option<Granted> {
    if recent(REFUSED_AT.load(SeqCst)) || recent(DEMOTED_AT.load(SeqCst)) {
        return None;
    }
    let rtkit = RTKIT.get_or_init(|| connect().ok()).as_ref()?;
    // the soft limit as rtkit requires and as SIGXCPU needs it, again: the last SIGXCPU raised it
    if !limit_rttime(rtkit.max_rttime) {
        return None;
    }
    // SAFETY: a plain system call returning this thread's id
    let tid = unsafe { libc::syscall(libc::SYS_gettid) } as i32;
    let place = WORKERS.iter().position(|w| w.compare_exchange(0, tid, SeqCst, SeqCst).is_ok())?;
    let granted = Granted(place);
    match rtkit.proxy.call::<_, _, ()>("MakeThreadRealtime", &(tid as u64, rtkit.priority)) {
        Ok(()) => Some(granted),
        Err(_) => {
            REFUSED_AT.store(clock(), SeqCst);
            None
        }
    }
}

/// rtkit's proxy on the system bus (calls given up after half a second: a hung bus held the
/// workers for its 25 s default), its limits read, and the SIGXCPU handler installed.
fn connect() -> zbus::Result<RtKit> {
    let _ = clock();
    let conn = zbus::blocking::connection::Builder::system()?.method_timeout(Duration::from_millis(500)).build()?;
    let proxy = zbus::blocking::Proxy::new(&conn, "org.freedesktop.RealtimeKit1", "/org/freedesktop/RealtimeKit1", "org.freedesktop.RealtimeKit1")?;
    let max_priority: i32 = proxy.get_property("MaxRealtimePriority")?;
    let max_rttime: i64 = proxy.get_property("RTTimeUSecMax")?;
    if max_priority < 1 || max_rttime <= 0 {
        return Err(zbus::Error::Failure("rtkit's limits can't be kept".into()));
    }
    install_demotion();
    // a low real-time priority, as the scheduler path asks (the audio thread's own is the device's)
    Ok(RtKit { proxy, priority: 2.min(max_priority) as u32, max_rttime: max_rttime as u64 })
}

/// `RLIMIT_RTTIME` within rtkit's `max` µs (see `session::rttime_limits`). False when it can't
/// be set.
fn limit_rttime(max: u64) -> bool {
    let mut now = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: plain calls with a filled-in limit
    unsafe {
        if libc::getrlimit(libc::RLIMIT_RTTIME, &mut now) != 0 {
            return false;
        }
        let (soft, hard) = crate::session::rttime_limits(now.rlim_cur, now.rlim_max, max);
        libc::setrlimit(libc::RLIMIT_RTTIME, &libc::rlimit { rlim_cur: soft, rlim_max: hard }) == 0
    }
}

/// SIGXCPU, sent to a real-time thread past the soft limit: that thread and every worker go back
/// to the normal class, where the limit no longer counts, and no worker asks rtkit for `PAUSE`.
/// Only plain system calls and atomics, `errno` kept: safe in a signal handler.
extern "C" fn demote_workers(_: libc::c_int) {
    // SAFETY: this thread's errno, read and put back around the calls below
    let errno = unsafe { *libc::__errno_location() };
    DEMOTED_AT.store(clock(), SeqCst);
    let normal = libc::sched_param { sched_priority: 0 };
    // SAFETY: plain system calls with a filled-in parameter; a thread that ended is refused
    unsafe {
        libc::sched_setscheduler(0, libc::SCHED_OTHER, &normal);
    }
    for w in &WORKERS {
        let tid = w.load(SeqCst);
        if tid != 0 {
            // SAFETY: as above
            unsafe {
                libc::sched_setscheduler(tid, libc::SCHED_OTHER, &normal);
            }
        }
    }
    // SAFETY: as above
    unsafe {
        *libc::__errno_location() = errno;
    }
}

fn install_demotion() {
    // SAFETY: a handler that only makes system calls, installed with a zeroed action
    unsafe {
        let mut act: libc::sigaction = std::mem::zeroed();
        act.sa_sigaction = demote_workers as *const () as libc::sighandler_t;
        act.sa_flags = libc::SA_RESTART;
        libc::sigemptyset(&mut act.sa_mask);
        libc::sigaction(libc::SIGXCPU, &act, std::ptr::null_mut());
    }
}
