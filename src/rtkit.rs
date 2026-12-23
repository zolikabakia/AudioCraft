//! Real-time priority for the track pool's workers through rtkit, the desktop's real-time broker,
//! for users who may not ask the scheduler themselves (ISSUES #831, #837). D-Bus is spoken in
//! pure Rust by zbus (already part of the Linux build through accesskit), so no C library is
//! linked and the program starts without one.
//!
//! rtkit grants the real-time class only under a limit on how long a real-time thread may run
//! without sleeping (`RLIMIT_RTTIME`). Past the soft limit the system sends SIGXCPU, past the
//! hard one SIGKILL. So the soft limit is half the hard one, SIGXCPU puts every worker back in the
//! normal class (the program is never ended for running late), and a worker under the limit
//! sleeps briefly now and then (`session::Rest`).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::SeqCst};

/// rtkit as found: its proxy and the priority asked for. None: missing or unusable; not asked
/// again.
struct RtKit {
    proxy: zbus::blocking::Proxy<'static>,
    priority: u32,
}

static RTKIT: OnceLock<Option<RtKit>> = OnceLock::new();

/// rtkit refused a worker once: the later ones don't ask (it allows a few requests a burst).
static REFUSED: AtomicBool = AtomicBool::new(false);

/// The workers made real-time, by thread id (0: a free place): SIGXCPU demotes them all.
static WORKERS: [AtomicI32; 64] = [const { AtomicI32::new(0) }; 64];

/// A worker made real-time through rtkit; dropped as the worker ends, it leaves `WORKERS`.
pub(crate) struct Granted(usize);

impl Drop for Granted {
    fn drop(&mut self) {
        WORKERS[self.0].store(0, SeqCst);
    }
}

/// This thread in the real-time class through rtkit, once; None when rtkit is missing, refused
/// it or refused one before. Every error is ignored: the worker then runs as it was.
pub(crate) fn make_realtime() -> Option<Granted> {
    if REFUSED.load(SeqCst) {
        return None;
    }
    let rtkit = RTKIT.get_or_init(|| connect().ok()).as_ref()?;
    // SAFETY: a plain system call returning this thread's id
    let tid = unsafe { libc::syscall(libc::SYS_gettid) } as i32;
    let place = WORKERS.iter().position(|w| w.compare_exchange(0, tid, SeqCst, SeqCst).is_ok())?;
    let granted = Granted(place);
    match rtkit.proxy.call::<_, _, ()>("MakeThreadRealtime", &(tid as u64, rtkit.priority)) {
        Ok(()) => Some(granted),
        Err(_) => {
            REFUSED.store(true, SeqCst);
            None
        }
    }
}

/// rtkit's proxy on the system bus, its limits read, `RLIMIT_RTTIME` set within them and the
/// SIGXCPU handler installed.
fn connect() -> zbus::Result<RtKit> {
    let conn = zbus::blocking::Connection::system()?;
    let proxy = zbus::blocking::Proxy::new(&conn, "org.freedesktop.RealtimeKit1", "/org/freedesktop/RealtimeKit1", "org.freedesktop.RealtimeKit1")?;
    let max_priority: i32 = proxy.get_property("MaxRealtimePriority")?;
    let max_rttime: i64 = proxy.get_property("RTTimeUSecMax")?;
    if max_priority < 1 || max_rttime <= 0 || !limit_rttime(max_rttime as u64) {
        return Err(zbus::Error::Failure("rtkit's limits can't be kept".into()));
    }
    install_demotion();
    // a low real-time priority, as the scheduler path asks (the audio thread's own is the device's)
    Ok(RtKit { proxy, priority: 2.min(max_priority) as u32 })
}

/// `RLIMIT_RTTIME` as rtkit requires (the hard limit at most `max` µs, never raised), the soft
/// limit at half the hard one so SIGXCPU comes first. False when it can't be set.
fn limit_rttime(max: u64) -> bool {
    let mut now = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: plain calls with a filled-in limit
    unsafe {
        if libc::getrlimit(libc::RLIMIT_RTTIME, &mut now) != 0 {
            return false;
        }
        let hard = now.rlim_max.min(max);
        let soft = now.rlim_cur.min(hard / 2);
        libc::setrlimit(libc::RLIMIT_RTTIME, &libc::rlimit { rlim_cur: soft, rlim_max: hard }) == 0
    }
}

/// SIGXCPU (a real-time worker past the soft limit; the signal goes to the process, not to the
/// worker) puts every worker back in the normal class, where the limit no longer counts. Only a
/// plain system call per worker: safe in a signal handler.
extern "C" fn demote_workers(_: libc::c_int) {
    let normal = libc::sched_param { sched_priority: 0 };
    for w in &WORKERS {
        let tid = w.load(SeqCst);
        if tid != 0 {
            // SAFETY: a plain system call with a filled-in parameter; a thread that ended is refused
            unsafe {
                libc::sched_setscheduler(tid, libc::SCHED_OTHER, &normal);
            }
        }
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
