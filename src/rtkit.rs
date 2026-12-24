//! Real-time priority for the track pool's workers through rtkit, the desktop's real-time broker,
//! for users who may not ask the scheduler themselves (ISSUES #831, #837, #844, #850). D-Bus is
//! spoken in pure Rust by zbus (already part of the Linux build through accesskit), so no C
//! library is linked and the program starts without one.
//!
//! rtkit grants the real-time class only under a limit on how long a real-time thread may run
//! without sleeping (`RLIMIT_RTTIME`). Past the soft limit the system sends SIGXCPU to that thread,
//! past the hard one SIGKILL. So the soft limit is half the hard one (`rttime_limits`), set again
//! before every grant (each SIGXCPU raises it by a second, past the hard limit), and SIGXCPU puts
//! the workers back in the normal class: the program is never ended for running late. A worker
//! under the limit also sleeps briefly now and then (`session::Rest`).
//!
//! The rules (the pause after a refusal or a demotion, whether a grant stands, the class a
//! demotion asks for, the limits) are plain functions built in the tests on every system; the
//! D-Bus and signal code is Linux only.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::time::{Duration, Instant};

/// After a refusal (rtkit allows a few requests a burst) or a demotion (a worker ran past the
/// soft limit), no worker asks for this long; then they ask again.
const PAUSE: Duration = Duration::from_secs(30);

/// When rtkit last refused, and when SIGXCPU last demoted the workers (`clock` times; 0: never).
static REFUSED_AT: AtomicU64 = AtomicU64::new(0);
static DEMOTED_AT: AtomicU64 = AtomicU64::new(0);

/// A demotion was refused (not a thread that had ended): real-time without a working demotion
/// ends in SIGKILL, so no worker asks again this session.
static DEMOTION_REFUSED: AtomicBool = AtomicBool::new(false);

/// When `clock` started: by the first `may_ask`, before rtkit is reached and the SIGXCPU handler
/// installed. The handler only reads it (`get_or_init` may block).
static START: OnceLock<Instant> = OnceLock::new();

/// Milliseconds since `START`, plus one (never 0; 1 before it started). Only an atomic load and a
/// clock read: safe in the signal handler.
fn clock() -> u64 {
    START.get().map_or(0, |s| s.elapsed().as_millis() as u64) + 1
}

/// Whether `at` (a `clock` time; 0: never) is within the `PAUSE` before `now`.
fn recent(at: u64, now: u64) -> bool {
    at != 0 && now.saturating_sub(at) < PAUSE.as_millis() as u64
}

/// Whether a worker may ask rtkit at `now`: no refusal or demotion within the last `PAUSE`, and no
/// demotion ever refused.
fn may_ask_at(now: u64, refused_at: u64, demoted_at: u64, demotion_refused: bool) -> bool {
    !demotion_refused && !recent(refused_at, now) && !recent(demoted_at, now)
}

/// Whether a worker may ask rtkit now; starts the clock (it never started, so one refusal or
/// SIGXCPU kept rtkit off for the session; ISSUES #850).
fn may_ask() -> bool {
    START.get_or_init(Instant::now);
    may_ask_at(clock(), REFUSED_AT.load(SeqCst), DEMOTED_AT.load(SeqCst), DEMOTION_REFUSED.load(SeqCst))
}

/// Whether a grant stands: no SIGXCPU demoted the workers while it was asked for (`DEMOTED_AT`
/// read before and after), and the soft limit is still at most half the hard one (µs): a
/// SIGXCPU in between raised it by a second, so this worker would get no warning (ISSUES #850).
fn grant_stands(demoted_before: u64, demoted_after: u64, soft: u64, hard: u64) -> bool {
    demoted_before == demoted_after && soft <= hard / 2
}

/// The steps of one request for real-time priority: rtkit and the scheduler on Linux
/// (`desktop`), a stand-in in the tests.
trait Steps {
    /// `DEMOTED_AT` now.
    fn demoted_at(&self) -> u64;
    /// `may_ask`.
    fn may_ask(&self) -> bool;
    /// `RLIMIT_RTTIME` within rtkit's limit (false: rtkit missing, or the limit can't be set).
    fn limit(&self) -> bool;
    /// The request itself: None when it can't be made, else rtkit's answer.
    fn ask(&self) -> Option<Answer>;
    /// `RLIMIT_RTTIME` (soft, hard) now.
    fn rttime(&self) -> Option<(u64, u64)>;
    /// This thread back in the normal class (`DEMOTED_POLICY`); false when refused.
    fn demote(&self) -> bool;
    /// rtkit refused, or gave no answer in time: no worker asks for `PAUSE` (`REFUSED_AT`).
    fn note_refusal(&self);
    /// This thread is in a real-time class now.
    fn is_realtime(&self) -> bool;
    /// A demotion was refused: no worker asks again (`DEMOTION_REFUSED`).
    fn note_demotion_refused(&self);
}

/// rtkit's answer to a request.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    Granted,
    Refused,
    /// No answer in time: the call was given up, but rtkit may still grant it.
    TimedOut,
}

/// How a request for real-time priority ended.
#[derive(Debug, PartialEq)]
enum Outcome {
    NotGranted,
    Granted,
    /// The grant didn't stand and putting the thread back was refused: it stays real-time, so
    /// it stays registered (the handler tries again) and rests.
    StillRealtime,
    /// The request timed out with the thread not real-time (yet): rtkit may still grant it, so
    /// it stays registered (the handler puts it back if it turns real-time and overruns) and
    /// rests (ISSUES #871).
    Pending,
}

/// One request for real-time priority, in its order (ISSUES #850, #855).
fn request(s: &impl Steps) -> Outcome {
    // read before anything else: a SIGXCPU from here on voids the grant (read after the checks,
    // one in between let a grant stand inside the pause; ISSUES #855)
    let demoted = s.demoted_at();
    if !s.may_ask() || !s.limit() {
        return Outcome::NotGranted;
    }
    let granted = match s.ask() {
        Some(Answer::Granted) => true,
        Some(answer) => {
            s.note_refusal();
            // a call given up after its timeout may have been granted all the same: such a thread
            // is put back too (left real-time, untracked and never resting, it met SIGKILL;
            // ISSUES #861); one not real-time yet may still be granted (ISSUES #871)
            if !s.is_realtime() {
                return if answer == Answer::TimedOut { Outcome::Pending } else { Outcome::NotGranted };
            }
            false
        }
        None => return Outcome::NotGranted,
    };
    if granted && s.rttime().is_some_and(|(soft, hard)| grant_stands(demoted, s.demoted_at(), soft, hard)) {
        return Outcome::Granted;
    }
    if s.demote() {
        return Outcome::NotGranted;
    }
    // put back refused: no worker asks again, and the limit a SIGXCPU raised is set again so this
    // thread gets its warning before the hard limit (ISSUES #855)
    s.note_demotion_refused();
    s.limit();
    Outcome::StillRealtime
}

/// The class a demotion asks for: the normal one, keeping rtkit's reset-on-fork flag, which an
/// unprivileged thread may not clear (plain `SCHED_OTHER` was always refused, and the overrunning
/// worker stayed real-time until SIGKILL; ISSUES #850).
const SCHED_OTHER: i32 = 0;
const SCHED_RESET_ON_FORK: i32 = 0x4000_0000;
const DEMOTED_POLICY: i32 = SCHED_OTHER | SCHED_RESET_ON_FORK;
#[cfg(target_os = "linux")]
const _: () = assert!(libc::SCHED_OTHER == SCHED_OTHER && libc::SCHED_RESET_ON_FORK == SCHED_RESET_ON_FORK);

/// `RLIMIT_RTTIME` (soft, hard) in µs for rtkit's limit `max`, from the limits now: the hard one
/// at most `max` (never raised), the soft one at half of it, so SIGXCPU comes first. Each SIGXCPU
/// raises the soft limit by a second, past the hard one: set again before every grant, it comes
/// back to half (ISSUES #837, #844).
fn rttime_limits(soft: u64, hard: u64, max: u64) -> (u64, u64) {
    let hard = hard.min(max);
    (soft.min(hard / 2), hard)
}

#[cfg(all(target_os = "linux", not(test)))]
pub(crate) use desktop::{Granted, make_realtime};

/// rtkit itself, over D-Bus, and the SIGXCPU handler (not in the tests, which reach no D-Bus).
#[cfg(all(target_os = "linux", not(test)))]
mod desktop {
    use super::*;
    use std::sync::atomic::AtomicI32;

    /// rtkit as found: its proxy, the priority asked for and its limit on running without a
    /// sleep (µs). None: missing or unusable; not asked again.
    struct RtKit {
        proxy: zbus::blocking::Proxy<'static>,
        priority: u32,
        max_rttime: u64,
    }

    static RTKIT: OnceLock<Option<RtKit>> = OnceLock::new();

    /// The workers made real-time, by thread id (0: a free place): SIGXCPU demotes them all.
    static WORKERS: [AtomicI32; 64] = [const { AtomicI32::new(0) }; 64];

    /// A worker made real-time through rtkit; dropped as the worker ends, it leaves `WORKERS`.
    pub(crate) struct Granted(usize);

    impl Drop for Granted {
        fn drop(&mut self) {
            WORKERS[self.0].store(0, SeqCst);
        }
    }

    /// This thread in the real-time class through rtkit (`request`); None when rtkit is missing
    /// or refused it, when `may_ask` says no, or when a SIGXCPU came while it was asked (the
    /// thread is put back). Also Some when putting it back was refused (it is real-time all the
    /// same: `Outcome::StillRealtime`) and when the request timed out (rtkit may still grant it:
    /// `Outcome::Pending`): it stays tracked and rests. Every other error is ignored: the worker
    /// then runs as it was.
    pub(crate) fn make_realtime() -> Option<Granted> {
        let steps = Desktop { granted: std::cell::Cell::new(None) };
        match request(&steps) {
            Outcome::NotGranted => None,
            Outcome::Granted | Outcome::StillRealtime | Outcome::Pending => steps.granted.take(),
        }
    }

    /// rtkit, connected on first use (None: missing or unusable; not asked again).
    fn rtkit() -> Option<&'static RtKit> {
        RTKIT.get_or_init(|| connect().ok()).as_ref()
    }

    /// `Steps` on a Linux desktop: the thread's place in `WORKERS`, taken just before asking.
    struct Desktop {
        granted: std::cell::Cell<Option<Granted>>,
    }

    impl Steps for Desktop {
        fn demoted_at(&self) -> u64 {
            DEMOTED_AT.load(SeqCst)
        }
        fn may_ask(&self) -> bool {
            may_ask()
        }
        // the soft limit as rtkit requires and as SIGXCPU needs it, again: the last SIGXCPU raised it
        fn limit(&self) -> bool {
            rtkit().is_some_and(|r| limit_rttime(r.max_rttime))
        }
        fn ask(&self) -> Option<Answer> {
            let rtkit = rtkit()?;
            // SAFETY: a plain system call returning this thread's id
            let tid = unsafe { libc::syscall(libc::SYS_gettid) } as i32;
            // registered first, so a SIGXCPU during the call demotes it too
            let place = WORKERS.iter().position(|w| w.compare_exchange(0, tid, SeqCst, SeqCst).is_ok())?;
            self.granted.set(Some(Granted(place)));
            Some(match rtkit.proxy.call::<_, _, ()>("MakeThreadRealtime", &(tid as u64, rtkit.priority)) {
                Ok(()) => Answer::Granted,
                // the connection's timeout gave the call up (zbus: an I/O error that timed out)
                Err(zbus::Error::InputOutput(e)) if e.kind() == std::io::ErrorKind::TimedOut => Answer::TimedOut,
                Err(_) => Answer::Refused,
            })
        }
        fn rttime(&self) -> Option<(u64, u64)> {
            rttime_now()
        }
        fn demote(&self) -> bool {
            demote(0)
        }
        fn note_refusal(&self) {
            REFUSED_AT.store(clock(), SeqCst);
        }
        fn is_realtime(&self) -> bool {
            // SAFETY: a plain system call on this thread
            let policy = unsafe { libc::sched_getscheduler(0) } & !libc::SCHED_RESET_ON_FORK;
            policy == libc::SCHED_FIFO || policy == libc::SCHED_RR
        }
        fn note_demotion_refused(&self) {
            DEMOTION_REFUSED.store(true, SeqCst);
        }
    }

    /// rtkit's proxy on the system bus (calls given up after half a second: a hung bus held the
    /// workers for its 25 s default), its limits read, and the SIGXCPU handler installed.
    fn connect() -> zbus::Result<RtKit> {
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

    /// `RLIMIT_RTTIME` (soft, hard) now, in µs.
    fn rttime_now() -> Option<(u64, u64)> {
        let mut now = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        // SAFETY: a plain call with a limit to fill in
        (unsafe { libc::getrlimit(libc::RLIMIT_RTTIME, &mut now) } == 0).then_some((now.rlim_cur, now.rlim_max))
    }

    /// `RLIMIT_RTTIME` within rtkit's `max` µs (see `rttime_limits`). False when it can't be set.
    fn limit_rttime(max: u64) -> bool {
        let Some((soft, hard)) = rttime_now() else { return false };
        let (soft, hard) = rttime_limits(soft, hard, max);
        // SAFETY: a plain call with a filled-in limit
        unsafe { libc::setrlimit(libc::RLIMIT_RTTIME, &libc::rlimit { rlim_cur: soft, rlim_max: hard }) == 0 }
    }

    /// Thread `tid` (0: this one) back in the normal class (`DEMOTED_POLICY`). True when done or
    /// when the thread has ended. A plain system call and an `errno` read: safe in a signal
    /// handler.
    fn demote(tid: i32) -> bool {
        let normal = libc::sched_param { sched_priority: 0 };
        // SAFETY: a plain system call with a filled-in parameter, then this thread's errno
        unsafe { libc::sched_setscheduler(tid, DEMOTED_POLICY, &normal) == 0 || *libc::__errno_location() == libc::ESRCH }
    }

    /// SIGXCPU, sent to a real-time thread past the soft limit: that thread and every worker go
    /// back to the normal class, where the limit no longer counts, and no worker asks rtkit for
    /// `PAUSE` (or again, if a demotion was refused). Only plain system calls and atomics,
    /// `errno` kept: safe in a signal handler.
    extern "C" fn demote_workers(_: libc::c_int) {
        // SAFETY: this thread's errno, read here and put back at the end
        let errno = unsafe { *libc::__errno_location() };
        DEMOTED_AT.store(clock(), SeqCst);
        let mut done = demote(0);
        for w in &WORKERS {
            let tid = w.load(SeqCst);
            if tid != 0 {
                done &= demote(tid);
            }
        }
        if !done {
            DEMOTION_REFUSED.store(true, SeqCst);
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
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ISSUES #844: the soft limit comes back to half the hard one after a SIGXCPU raised it by a
    /// second; the hard one never rises past rtkit's.
    #[test]
    fn issue844_the_rttime_limit_comes_back_to_half_the_hard_one() {
        assert_eq!(rttime_limits(1_100_000, 200_000, 200_000), (100_000, 200_000), "after a SIGXCPU");
        assert_eq!(rttime_limits(u64::MAX, u64::MAX, 200_000), (100_000, 200_000), "unlimited before");
        assert_eq!(rttime_limits(50_000, 150_000, 200_000), (50_000, 150_000), "lower ones are kept");
    }

    /// ISSUES #850: the clock runs once a worker has asked whether it may ask rtkit (it never
    /// started, so a pause never ended).
    #[test]
    fn issue850_the_clock_runs_once_asked() {
        assert!(may_ask(), "(nothing refused or demoted in the tests)");
        let a = clock();
        std::thread::sleep(Duration::from_millis(30));
        assert!(clock() >= a + 20, "the clock runs: {a} then {}", clock());
    }

    /// ISSUES #844, #850: after a refusal or a demotion no worker asks for `PAUSE`, then they ask
    /// again; a refused demotion stops the asking for good.
    #[test]
    fn issue850_the_pause_after_a_refusal_ends() {
        let p = PAUSE.as_millis() as u64;
        assert!(may_ask_at(5, 0, 0, false), "nothing happened yet");
        assert!(!may_ask_at(1000 + p - 1, 1000, 0, false) && !may_ask_at(1000 + p - 1, 0, 1000, false), "within the pause");
        assert!(may_ask_at(1000 + p, 1000, 0, false) && may_ask_at(1000 + p, 0, 1000, false), "the pause ends");
        assert!(!may_ask_at(1000 + 10 * p, 0, 0, true), "a refused demotion: never again");
    }

    /// ISSUES #850: a demotion asks for the normal class with rtkit's reset-on-fork flag kept (an
    /// unprivileged thread may not clear it: plain SCHED_OTHER was refused).
    #[test]
    fn issue850_the_demotion_keeps_reset_on_fork() {
        assert_eq!(DEMOTED_POLICY & SCHED_RESET_ON_FORK, SCHED_RESET_ON_FORK, "the flag is kept");
        assert_eq!(DEMOTED_POLICY & !SCHED_RESET_ON_FORK, SCHED_OTHER, "the normal class");
    }

    /// A stand-in for rtkit and the scheduler: what each step answers, and what was done.
    #[derive(Default)]
    struct Fake {
        /// `DEMOTED_AT`, raised by a SIGXCPU during `may_ask` when `sigxcpu_while_checking` is set.
        demoted: std::cell::Cell<u64>,
        sigxcpu_while_checking: bool,
        /// rtkit grants; the thread is real-time though rtkit said no (a timed-out call); the soft
        /// limit after the grant; the put-back works.
        grants: bool,
        realtime_anyway: bool,
        /// rtkit gives no answer in time.
        times_out: bool,
        soft: u64,
        demotes: bool,
        limits: std::cell::Cell<u32>,
        refusal: std::cell::Cell<bool>,
        demotion_refused: std::cell::Cell<bool>,
    }

    impl Steps for Fake {
        fn demoted_at(&self) -> u64 {
            self.demoted.get()
        }
        fn may_ask(&self) -> bool {
            if self.sigxcpu_while_checking {
                self.demoted.set(self.demoted.get() + 1);
            }
            true
        }
        fn limit(&self) -> bool {
            self.limits.set(self.limits.get() + 1);
            true
        }
        fn ask(&self) -> Option<Answer> {
            Some(if self.times_out {
                Answer::TimedOut
            } else if self.grants {
                Answer::Granted
            } else {
                Answer::Refused
            })
        }
        fn rttime(&self) -> Option<(u64, u64)> {
            Some((self.soft, 200_000))
        }
        fn demote(&self) -> bool {
            self.demotes
        }
        fn note_refusal(&self) {
            self.refusal.set(true);
        }
        fn is_realtime(&self) -> bool {
            self.realtime_anyway
        }
        fn note_demotion_refused(&self) {
            self.demotion_refused.set(true);
        }
    }

    /// ISSUES #855: a grant that doesn't stand, whose put-back is refused, stops the asking for
    /// the session and sets the limit again (the thread stays real-time: still registered and
    /// resting); a plain grant stands, a refusal starts the pause.
    #[test]
    fn issue855_a_refused_put_back_stops_the_asking_and_sets_the_limit_again() {
        let plain = Fake { grants: true, soft: 100_000, demotes: true, ..Fake::default() };
        assert_eq!(request(&plain), Outcome::Granted, "a plain grant stands");
        let refused = Fake { grants: false, ..Fake::default() };
        assert_eq!(request(&refused), Outcome::NotGranted);
        assert!(refused.refusal.get(), "a refusal starts the pause");
        let back = Fake { grants: true, soft: 1_100_000, demotes: true, ..Fake::default() };
        assert_eq!(request(&back), Outcome::NotGranted, "a grant under a raised limit is put back");
        let stuck = Fake { grants: true, soft: 1_100_000, demotes: false, ..Fake::default() };
        assert_eq!(request(&stuck), Outcome::StillRealtime, "put back refused: still real-time");
        assert!(stuck.demotion_refused.get(), "no worker asks again");
        assert_eq!(stuck.limits.get(), 2, "and the limit is set again");
    }

    /// ISSUES #861: a request rtkit refused (a call given up after its timeout) whose thread is
    /// real-time all the same is put back, or kept tracked and resting when that is refused: never
    /// left real-time as not granted.
    #[test]
    fn issue861_a_timed_out_request_that_was_granted_is_put_back() {
        let back = Fake { realtime_anyway: true, demotes: true, ..Fake::default() };
        assert_eq!(request(&back), Outcome::NotGranted);
        assert!(back.refusal.get(), "(counted as a refusal: the pause starts)");
        let stuck = Fake { realtime_anyway: true, demotes: false, ..Fake::default() };
        assert_eq!(request(&stuck), Outcome::StillRealtime, "put back refused: tracked and resting");
        assert!(stuck.demotion_refused.get(), "no worker asks again");
        let plain = Fake::default();
        assert_eq!(request(&plain), Outcome::NotGranted, "a plain refusal");
    }

    /// ISSUES #871: a request that timed out with the thread not real-time (yet) keeps the thread
    /// registered (and resting), so the handler can put it back if rtkit grants it late; a plain
    /// refusal doesn't.
    #[test]
    fn issue871_a_timed_out_request_keeps_the_thread_registered() {
        let late = Fake { times_out: true, ..Fake::default() };
        assert_eq!(request(&late), Outcome::Pending, "kept registered");
        assert!(late.refusal.get(), "(the pause starts all the same)");
        assert_eq!(request(&Fake::default()), Outcome::NotGranted, "a refusal lets it go");
        let granted_anyway = Fake { times_out: true, realtime_anyway: true, demotes: true, ..Fake::default() };
        assert_eq!(request(&granted_anyway), Outcome::NotGranted, "(real-time already: put back, #861)");
    }

    /// ISSUES #855: a SIGXCPU while the checks before asking run voids the grant (`DEMOTED_AT`
    /// is read before them; read after, the grant stood inside the pause).
    #[test]
    fn issue855_a_sigxcpu_before_asking_voids_the_grant() {
        let f = Fake { sigxcpu_while_checking: true, grants: true, soft: 100_000, demotes: true, ..Fake::default() };
        assert_eq!(request(&f), Outcome::NotGranted, "the grant doesn't stand");
    }

    /// ISSUES #850: a grant stands only if no SIGXCPU came while it was asked for and the soft
    /// limit is still at most half the hard one.
    #[test]
    fn issue850_a_grant_during_a_sigxcpu_does_not_stand() {
        assert!(grant_stands(7, 7, 100_000, 200_000), "a plain grant");
        assert!(!grant_stands(7, 9, 100_000, 200_000), "a demotion came meanwhile");
        assert!(!grant_stands(7, 7, 1_100_000, 200_000), "the soft limit raised past the hard one");
    }
}
