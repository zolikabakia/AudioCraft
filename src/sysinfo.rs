//! Free disk space, this program's memory and CPU use, for the status bar. Windows and Linux
//! ask the system directly; elsewhere the values are simply not shown.

use std::time::Instant;

#[derive(Default, Clone, Copy, Debug)]
pub struct Snapshot {
    /// Free bytes on the drive holding the current file (or the working folder).
    pub disk_free: Option<u64>,
    /// Working set of this program, bytes.
    pub mem: Option<u64>,
    /// CPU use of this program, percent of the whole processor (all cores), as Task Manager shows.
    pub cpu: Option<f32>,
}

#[derive(Default)]
pub struct Monitor {
    last: Option<(Instant, u64)>,
    pub snap: Snapshot,
    at: Option<Instant>,
    /// The free-space question on its way (asked on a helper thread: on a network share that
    /// dropped it can take seconds; REVIEW item 151), when it went out and for which folder.
    disk: Option<(std::sync::mpsc::Receiver<Option<u64>>, Instant, std::path::PathBuf)>,
    /// The folder the shown free space is for.
    disk_dir: Option<std::path::PathBuf>,
    /// The folder of each question still running, given up on included (a hung share never
    /// answers: at most `MAX_DISK_QUESTIONS` wait for one folder, so they can't pile up, and a
    /// folder of its own is still asked: one shared count left the readout blank for every
    /// folder after four; ISSUES #757).
    asking: std::sync::Arc<std::sync::Mutex<Vec<std::path::PathBuf>>>,
}

/// How long a free-space question may take before it is given up and asked again.
const DISK_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);
/// Free-space questions that may be out at once for one volume (`volume_of`), given up ones
/// included.
const MAX_DISK_QUESTIONS: usize = 4;
/// And for all volumes together; a volume with no question out is still asked (ISSUES #769).
const MAX_DISK_QUESTIONS_ALL: usize = 16;

/// The volume a folder is on, as far as can be told without asking the disk (which may be the
/// share that hangs): the drive (`C:`), the server of a network path (`\\nas`: its shares hang
/// together), on Linux the mount point it is under (from `/proc/self/mountinfo`), or else the
/// root and first two folders (`/mnt/nas`). Hung questions were counted per folder, and one
/// server's folders took every place (ISSUES #769).
fn volume_of(d: &std::path::Path) -> String {
    volume_in(d, &mount_points())
}

/// `volume_of` with the system's mount points given: a folder under a mount point is on that
/// mount (the deepest that holds it). Keyed on the root and two folders alone, a hung NFS mount
/// at `/home/me/nas` and a local `/home/me/work` were one volume, and the mount's hung
/// questions took the local folder's places (ISSUES #786).
fn volume_in(d: &std::path::Path, mounts: &[std::path::PathBuf]) -> String {
    use std::path::{Component, Prefix};
    let mut parts = d.components();
    match parts.next() {
        Some(Component::Prefix(p)) => match p.kind() {
            Prefix::UNC(server, _) | Prefix::VerbatimUNC(server, _) => format!("\\\\{}", server.to_string_lossy().to_lowercase()),
            _ => p.as_os_str().to_string_lossy().to_lowercase(),
        },
        first => {
            // the root mount holds everything: it names no volume of its own (a folder under no
            // other mount keeps the key below)
            if let Some(m) = mounts.iter().filter(|m| m.components().count() > 1 && d.starts_with(m)).max_by_key(|m| m.components().count()) {
                return format!("mount:{}", m.display());
            }
            let rest: Vec<String> = first.into_iter().chain(parts).take(3).map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
            rest.join("/")
        }
    }
}

/// The mount points `/proc/self/mountinfo` lists (Linux: read from the kernel's table, never
/// from the mounted disks); none elsewhere.
fn mount_points() -> Vec<std::path::PathBuf> {
    #[cfg(test)]
    if let Some(m) = MOUNTS_TEST.with(|c| c.borrow().clone()) {
        return m;
    }
    #[cfg(target_os = "linux")]
    if let Ok(t) = std::fs::read_to_string("/proc/self/mountinfo") {
        return parse_mountinfo(&t);
    }
    Vec::new()
}

#[cfg(test)]
thread_local! {
    /// For tests: the mount table `mount_points` gives on this thread (the machine's own is not
    /// the test's: GitHub's Linux machines mount /mnt).
    pub static MOUNTS_TEST: std::cell::RefCell<Option<Vec<std::path::PathBuf>>> = const { std::cell::RefCell::new(None) };
}

/// The mount points (the fifth field) of `mountinfo` text, with its octal escapes (`\040` for a
/// space) read back.
#[cfg_attr(not(any(test, target_os = "linux")), allow(dead_code))]
fn parse_mountinfo(t: &str) -> Vec<std::path::PathBuf> {
    let unescape = |s: &str| {
        let b = s.as_bytes();
        let mut out = Vec::with_capacity(b.len());
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'\\' && i + 3 < b.len() && b[i + 1..i + 4].iter().all(|c| (b'0'..=b'7').contains(c)) {
                out.push(((b[i + 1] - b'0') << 6) | ((b[i + 2] - b'0') << 3) | (b[i + 3] - b'0'));
                i += 4;
            } else {
                out.push(b[i]);
                i += 1;
            }
        }
        std::path::PathBuf::from(String::from_utf8_lossy(&out).into_owned())
    };
    t.lines().filter_map(|l| l.split(' ').nth(4)).map(unescape).collect()
}


impl Monitor {
    /// Refresh about once a second.
    pub fn tick(&mut self, path: Option<&std::path::Path>) -> Snapshot {
        self.tick_with(path, imp::disk_free, DISK_TIMEOUT)
    }

    /// `tick` with the free-space question and how long it may take given (tests use a slow
    /// one). It is asked on a helper thread and its answer shown when it comes; not asked again
    /// while one is out, unless that one is older than `timeout` or for another folder (a
    /// question that hung stopped the readout for the rest of the session; ISSUES #561).
    pub fn tick_with(&mut self, path: Option<&std::path::Path>, free: fn(&std::path::Path) -> Option<u64>, timeout: std::time::Duration) -> Snapshot {
        if let Some((rx, _, d)) = &self.disk {
            match rx.try_recv() {
                Ok(v) => {
                    self.snap.disk_free = v;
                    self.disk_dir = Some(d.clone());
                    self.disk = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.disk = None,
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if self
            .at
            .map(|t| t.elapsed().as_secs_f32() < 1.0)
            .unwrap_or(false)
        {
            return self.snap;
        }
        self.at = Some(Instant::now());
        let dir = path
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .or_else(|| std::env::current_dir().ok());
        // another folder: the free space shown is another drive's, and a question still out for
        // the old folder is given up; one out too long is given up too
        if self.disk.as_ref().is_some_and(|q| Some(&q.2) != dir.as_ref()) {
            self.disk = None;
        }
        if dir != self.disk_dir {
            self.snap.disk_free = None;
        }
        if self.disk.as_ref().is_some_and(|q| q.1.elapsed() > timeout) {
            self.disk = None;
        }
        let room = |d: &std::path::Path| {
            let running = self.asking.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let v = volume_of(d);
            let here = running.iter().filter(|r| volume_of(r) == v).count();
            here < MAX_DISK_QUESTIONS && (running.len() < MAX_DISK_QUESTIONS_ALL || here == 0)
        };
        if self.disk.is_none()
            && let Some(d) = dir
            && room(&d)
        {
            let (tx, rx) = std::sync::mpsc::channel();
            let asking = self.asking.clone();
            asking.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(d.clone());
            let dd = d.clone();
            // its folder leaves the list however the question ends
            let forget = move |asking: &std::sync::Mutex<Vec<std::path::PathBuf>>, d: &std::path::Path| {
                let mut running = asking.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if let Some(i) = running.iter().position(|r| r.as_path() == d) {
                    running.swap_remove(i);
                }
            };
            let asked = std::thread::Builder::new().name("disk-free".into()).spawn(move || {
                let _ = tx.send(free(&dd));
                forget(&asking, &dd);
            });
            if asked.is_ok() {
                self.disk = Some((rx, Instant::now(), d));
            } else {
                forget(&self.asking, &d);
            }
        }
        self.snap.mem = imp::memory();
        if let Some(cpu_now) = imp::cpu_time_100ns() {
            let now = Instant::now();
            if let Some((t0, c0)) = self.last {
                let wall = now.duration_since(t0).as_secs_f64();
                if wall > 0.0 {
                    let busy = (cpu_now.saturating_sub(c0)) as f64 * 1e-7;
                    // share of all logical processors, like Task Manager's Processes tab
                    let cores = std::thread::available_parallelism()
                        .map(|n| n.get())
                        .unwrap_or(1)
                        .max(1) as f64;
                    self.snap.cpu = Some((busy / wall / cores * 100.0).clamp(0.0, 100.0) as f32);
                }
            }
            self.last = Some((now, cpu_now));
        }
        self.snap
    }
}

/// This program's working set (resident memory), bytes (None where it can't be asked).
pub fn process_memory() -> Option<u64> {
    imp::memory()
}

/// Memory the program can still allocate (None where it can't be asked).
pub fn available_memory() -> Option<u64> {
    #[cfg(test)]
    if let Some(free) = FREE_MEMORY_TEST.with(|c| c.get()) {
        return Some(free);
    }
    imp::available()
}

#[cfg(test)]
thread_local! {
    /// For tests: the free memory `available_memory` reports on this thread (a computer short
    /// of memory, without using it up).
    pub static FREE_MEMORY_TEST: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

#[cfg(windows)]
mod imp {
    use std::os::windows::ffi::OsStrExt;

    #[repr(C)]
    #[derive(Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }

    #[repr(C)]
    #[derive(Default)]
    struct MemoryStatusEx {
        length: u32,
        memory_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page_file: u64,
        avail_page_file: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended_virtual: u64,
    }

    /// Memory the program can still allocate: the system's commit headroom (RAM plus page
    /// file); past it an allocation fails.
    pub fn available() -> Option<u64> {
        let mut m = MemoryStatusEx {
            length: std::mem::size_of::<MemoryStatusEx>() as u32,
            ..Default::default()
        };
        // SAFETY: the struct has the documented layout and its size is set.
        let ok = unsafe { GlobalMemoryStatusEx(&mut m) };
        if ok != 0 {
            Some(m.avail_page_file.min(m.avail_virtual))
        } else {
            None
        }
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(m: *mut MemoryStatusEx) -> i32;
        fn GetDiskFreeSpaceExW(
            dir: *const u16,
            free_to_caller: *mut u64,
            total: *mut u64,
            total_free: *mut u64,
        ) -> i32;
        fn GetCurrentProcess() -> *mut core::ffi::c_void;
        fn GetProcessTimes(
            p: *mut core::ffi::c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
        fn K32GetProcessMemoryInfo(
            p: *mut core::ffi::c_void,
            counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
    }

    pub fn disk_free(dir: &std::path::Path) -> Option<u64> {
        let wide: Vec<u16> = dir
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let (mut free, mut total, mut tfree) = (0u64, 0u64, 0u64);
        // SAFETY: the path is NUL-terminated and the out pointers point at live u64s.
        let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, &mut total, &mut tfree) };
        if ok != 0 { Some(free) } else { None }
    }

    pub fn memory() -> Option<u64> {
        let mut c = ProcessMemoryCounters {
            cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
            ..Default::default()
        };
        // SAFETY: the counters struct has the documented layout and its size is passed in.
        let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
        if ok != 0 {
            Some(c.working_set_size as u64)
        } else {
            None
        }
    }

    pub fn cpu_time_100ns() -> Option<u64> {
        let (mut a, mut b, mut k, mut u) = (
            FileTime::default(),
            FileTime::default(),
            FileTime::default(),
            FileTime::default(),
        );
        // SAFETY: four live FILETIME out parameters for the current process.
        let ok = unsafe { GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut k, &mut u) };
        if ok == 0 {
            return None;
        }
        let t = |f: &FileTime| ((f.high as u64) << 32) | f.low as u64;
        Some(t(&k) + t(&u))
    }
}

#[cfg(target_os = "linux")]
mod imp {
    /// Memory the program can still take: available RAM plus free swap.
    pub fn available() -> Option<u64> {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        let kb = |key: &str| -> Option<u64> {
            text.lines()
                .find(|l| l.starts_with(key))?
                .split_whitespace()
                .nth(1)?
                .parse::<u64>()
                .ok()
        };
        Some((kb("MemAvailable:")? + kb("SwapFree:").unwrap_or(0)) * 1024)
    }

    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    pub fn disk_free(dir: &std::path::Path) -> Option<u64> {
        let path = CString::new(dir.as_os_str().as_bytes()).ok()?;
        let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
        // SAFETY: `path` is NUL-terminated and `stat` is a live, correctly typed out parameter.
        if unsafe { libc::statvfs(path.as_ptr(), &mut stat) } != 0 {
            return None;
        }
        if stat.f_bavail > 0 && stat.f_frsize > 0 {
            Some(stat.f_bavail.saturating_mul(stat.f_frsize as u64))
        } else {
            Some(0)
        }
    }

    pub fn memory() -> Option<u64> {
        super::parse_vm_rss(&std::fs::read_to_string("/proc/self/status").ok()?)
    }

    pub fn cpu_time_100ns() -> Option<u64> {
        // /proc/self/stat counts utime and stime in clock ticks, not in seconds.
        let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
        if hz <= 0 {
            return None;
        }
        super::parse_cpu_ticks(&std::fs::read_to_string("/proc/self/stat").ok()?, hz as u64)
    }
}

#[cfg(all(not(windows), not(target_os = "linux")))]
mod imp {
    pub fn available() -> Option<u64> {
        None
    }

    pub fn disk_free(_dir: &std::path::Path) -> Option<u64> {
        None
    }
    pub fn memory() -> Option<u64> {
        None
    }
    pub fn cpu_time_100ns() -> Option<u64> {
        None
    }
}

/// Resident set size from a `/proc/self/status` snapshot, in bytes.
#[cfg(any(test, target_os = "linux"))]
fn parse_vm_rss(text: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.starts_with("VmRSS:"))?;
    let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb.saturating_mul(1024))
}

/// User + system CPU ticks from a `/proc/self/stat` snapshot, in 100 ns units.
/// The command name in field 2 can contain spaces and parentheses, so split after its last ')'.
#[cfg(any(test, target_os = "linux"))]
fn parse_cpu_ticks(text: &str, ticks_per_sec: u64) -> Option<u64> {
    let after_comm = &text[text.rfind(')')? + 1..];
    let f: Vec<&str> = after_comm.split_whitespace().collect();
    let utime: u64 = f.get(11)?.parse().ok()?;
    let stime: u64 = f.get(12)?.parse().ok()?;
    Some(utime.checked_add(stime)?.saturating_mul(10_000_000) / ticks_per_sec.max(1))
}

#[cfg(test)]
mod tests {
    #[cfg(any(test, target_os = "linux"))]
    #[test]
    fn parses_proc_status_and_stat() {
        let status = "Name:\taudiocraft\nVmPeak:\t 900000 kB\nVmRSS:\t  12345 kB\nThreads:\t4\n";
        assert_eq!(super::parse_vm_rss(status), Some(12345 * 1024));
        assert_eq!(super::parse_vm_rss("Name:\taudiocraft\n"), None);
        let stat = "1234 (my (odd) name) S 1 2 3 4 5 6 7 8 9 10 20 5 0 0";
        assert_eq!(super::parse_cpu_ticks(stat, 100), Some(2_500_000));
        assert_eq!(super::parse_cpu_ticks(stat, 0), Some(250_000_000));
    }

    /// ISSUES #561: a free-space question that never answers is given up after its time and
    /// asked again; another folder asks at once and never shows the old drive's free space.
    #[test]
    fn issue561_a_hung_free_space_question_is_asked_again() {
        use std::path::Path;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::Duration;
        static RELEASE: AtomicBool = AtomicBool::new(false);
        fn hang(_: &Path) -> Option<u64> {
            while !RELEASE.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(5));
            }
            None
        }
        fn answer(_: &Path) -> Option<u64> {
            Some(42)
        }
        fn answer_later(_: &Path) -> Option<u64> {
            Some(43)
        }
        struct Release;
        impl Drop for Release {
            fn drop(&mut self) {
                RELEASE.store(true, Ordering::Relaxed);
            }
        }
        let _release = Release;
        let until = |m: &mut super::Monitor, path: &Path, free: fn(&Path) -> Option<u64>, timeout: Duration, want: Option<u64>| {
            let start = std::time::Instant::now();
            while start.elapsed() < Duration::from_secs(5) {
                m.at = None; // past the once-a-second pace
                if m.tick_with(Some(path), free, timeout).disk_free == want {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            false
        };
        let (a, b) = (Path::new("one/x.wav"), Path::new("two/y.wav"));
        let mut m = super::Monitor::default();
        // a question for folder one hangs; past its time it is asked again (and answered)
        m.tick_with(Some(a), hang, Duration::from_millis(50));
        std::thread::sleep(Duration::from_millis(80));
        assert!(until(&mut m, a, answer, Duration::from_millis(50), Some(42)), "asked again after the hung one");
        // (the answer to the question asked after that one is taken, within the pace: nothing
        // is out when the folder changes)
        let start = std::time::Instant::now();
        while m.disk.is_some() && start.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(5));
            m.at = Some(std::time::Instant::now());
            m.tick_with(Some(a), answer, Duration::from_millis(50));
        }
        // folder two while its question hangs (a long time allowed): folder one's 42 is not shown
        m.at = None;
        let snap = m.tick_with(Some(b), hang, Duration::from_secs(60));
        assert_eq!(snap.disk_free, None, "another drive's free space is not shown");
        assert_eq!(m.disk.as_ref().map(|q| q.2.clone()), Some(Path::new("two").to_path_buf()), "(folder two's question is out)");
        // and back to folder one: asked at once (a new answer), though folder two's question is
        // still out
        assert!(until(&mut m, a, answer_later, Duration::from_secs(60), Some(43)), "another folder asks at once");
    }

    /// ISSUES #757: after four questions for one folder hung (each given up), a question for
    /// another folder still goes out and its free space is shown.
    #[test]
    fn issue757_another_folder_is_asked_after_hung_questions() {
        use std::path::Path;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::Duration;
        static RELEASE: AtomicBool = AtomicBool::new(false);
        fn hang(_: &Path) -> Option<u64> {
            while !RELEASE.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(5));
            }
            None
        }
        fn answer(_: &Path) -> Option<u64> {
            Some(77)
        }
        struct Release;
        impl Drop for Release {
            fn drop(&mut self) {
                RELEASE.store(true, Ordering::Relaxed);
            }
        }
        let _release = Release;
        let (a, b) = (Path::new("dead/x.wav"), Path::new("alive/y.wav"));
        let mut m = super::Monitor::default();
        // folder one's questions hang, each given up after its time, until four wait
        let start = std::time::Instant::now();
        while m.asking.lock().unwrap().len() < super::MAX_DISK_QUESTIONS && start.elapsed() < Duration::from_secs(5) {
            m.at = None;
            m.tick_with(Some(a), hang, Duration::from_millis(10));
            std::thread::sleep(Duration::from_millis(15));
        }
        assert_eq!(m.asking.lock().unwrap().len(), super::MAX_DISK_QUESTIONS, "(four hung questions wait)");
        // another folder: asked, and its free space shown
        let start = std::time::Instant::now();
        let mut shown = None;
        while shown.is_none() && start.elapsed() < Duration::from_secs(5) {
            m.at = None;
            shown = m.tick_with(Some(b), answer, Duration::from_secs(60)).disk_free;
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(shown, Some(77), "the other folder is asked and shown");
    }

    /// ISSUES #786: on Linux a folder's volume is the mount it is under (from the mount table),
    /// so a hung NFS mount and a local folder under one parent count apart.
    #[test]
    fn folders_on_different_mounts_under_one_parent_are_different_volumes() {
        // ISSUES #786: a hung NFS mount at /home/me/nas and a local /home/me/work: two volumes
        let info = "22 1 8:1 / / rw - ext4 /dev/sda1 rw\n\
                    40 22 0:50 / /home rw - ext4 /dev/sda2 rw\n\
                    61 40 0:60 / /home/me/nas rw - nfs4 nas:/export rw\n\
                    62 40 0:61 / /media/me/USB\\040Stick rw - vfat /dev/sdb1 rw\n";
        let mounts = super::parse_mountinfo(info);
        assert_eq!(mounts.len(), 4);
        assert_eq!(mounts[3], std::path::PathBuf::from("/media/me/USB Stick"), "an escaped space is read back");
        let v = |p: &str| super::volume_in(std::path::Path::new(p), &mounts);
        assert_ne!(v("/home/me/nas/takes"), v("/home/me/work"), "the mount and the local folder are two volumes");
        assert_eq!(v("/home/me/nas/takes"), v("/home/me/nas/mixes"), "one mount's folders are one volume");
        assert_eq!(v("/home/me/work"), v("/home/you/music"), "both on /home");
        assert_ne!(v("/media/me/USB Stick/a"), v("/media/me/other"), "a mount with a space in its name");
        // the root mount names no volume: folders under no other mount keep their own key
        assert_ne!(v("/mnt/nas/a"), v("/mnt/usb/a"), "two folders under only the root mount");
        // no mount table (not Linux): the root and two folders, as before
        let bare = |p: &str| super::volume_in(std::path::Path::new(p), &[]);
        assert_eq!(bare("/mnt/nas/a"), bare("/mnt/nas/b"));
        assert_ne!(bare("/mnt/nas/a"), bare("/mnt/usb/a"));
    }

    /// ISSUES #769: the questions about four folders of one hung server take at most four
    /// places (they were counted per folder, and 16 blanked the readout everywhere); a local
    /// folder is then asked and shown.
    #[test]
    fn a_hung_server_leaves_room_for_a_local_folder() {
        use std::path::Path;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::Duration;
        static RELEASE: AtomicBool = AtomicBool::new(false);
        fn hang(_: &Path) -> Option<u64> {
            while !RELEASE.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(5));
            }
            None
        }
        fn answer(_: &Path) -> Option<u64> {
            Some(77)
        }
        struct Release;
        impl Drop for Release {
            fn drop(&mut self) {
                RELEASE.store(true, Ordering::Relaxed);
            }
        }
        let _release = Release;
        // no mount table: the folders' own paths tell their volumes, on every system
        super::MOUNTS_TEST.with(|c| *c.borrow_mut() = Some(vec![]));
        let (server, local) = if cfg!(windows) { (r"\\nas", r"C:\work\song.wav") } else { ("/mnt/nas", "/home/me/song.wav") };
        let shares: Vec<String> = ["a", "b", "c", "d"].iter().map(|s| format!("{server}/{s}/take.wav")).collect();
        // and three more hung servers: 16 questions out in all, the most there may be
        let more: Vec<String> = (2..5).flat_map(|n| ["a", "b"].map(|s| format!("{server}{n}/{s}/take.wav"))).collect();
        let mut m = super::Monitor::default();
        // each share folder asked again and again, every question hanging and given up
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_millis(400) {
            for f in &shares {
                m.at = None;
                m.tick_with(Some(Path::new(f)), hang, Duration::from_millis(1));
                std::thread::sleep(Duration::from_millis(3));
            }
        }
        let waiting = m.asking.lock().unwrap().len();
        assert!(waiting <= super::MAX_DISK_QUESTIONS, "one server takes at most four places: {waiting}");
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_millis(400) {
            for f in &more {
                m.at = None;
                m.tick_with(Some(Path::new(f)), hang, Duration::from_millis(1));
                std::thread::sleep(Duration::from_millis(3));
            }
        }
        assert_eq!(m.asking.lock().unwrap().len(), super::MAX_DISK_QUESTIONS_ALL, "(four hung servers: every place taken)");
        let start = std::time::Instant::now();
        let mut shown = None;
        while shown.is_none() && start.elapsed() < Duration::from_secs(5) {
            m.at = None;
            shown = m.tick_with(Some(Path::new(local)), answer, Duration::from_secs(60)).disk_free;
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(shown, Some(77), "the local folder is asked and shown");
        assert_eq!(super::volume_of(Path::new(&shares[0]).parent().unwrap()), super::volume_of(Path::new(&shares[3]).parent().unwrap()), "(one volume)");
    }

    #[test]
    fn readings_are_sane_when_available() {
        let mut m = super::Monitor::default();
        let s = m.tick(None);
        if let Some(f) = s.disk_free {
            assert!(f > 0);
        }
        if let Some(b) = s.mem {
            assert!(b > 1024 * 1024);
        }
    }
}
