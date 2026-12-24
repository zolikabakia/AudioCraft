//! macOS: the files Finder asks AudioCraft to open (Open With, a file dropped on the Dock icon, a
//! launch from Finder) come as an Apple Event, not as arguments: the application delegate's
//! `application:openURLs:` takes them and hands them to `instance::system_opened`, and the next
//! frame opens them (ISSUES #164, #624). winit sets a delegate of its own and needs it to stay
//! (another one in its place aborted every start: ISSUES #862), so the method is added to winit's
//! delegate class instead, after the event loop is made and before it runs (a launch from Finder
//! hands its files over during the launch).

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, Sel};
use objc2::{ffi, sel};
use objc2_app_kit::NSApplication;
use objc2_foundation::{MainThreadMarker, NSArray, NSURL};

/// `application:openURLs:` on winit's delegate (added by `install`): the files' paths to the
/// open queue. Never panics (a panic here could not unwind into AppKit).
unsafe extern "C" fn open_urls(_this: *mut AnyObject, _cmd: Sel, _app: *mut AnyObject, urls: *mut NSArray<NSURL>) {
    // SAFETY: AppKit passes the array of URLs, or nil
    let Some(urls) = (unsafe { urls.as_ref() }) else { return };
    // SAFETY: `path` reads a file URL's path (None for other kinds of URL)
    let paths: Vec<std::path::PathBuf> = urls.iter().filter_map(|u| unsafe { u.path() }).map(|p| std::path::PathBuf::from(p.to_string())).collect();
    // CI's proof that the event arrives (ISSUES #878): the paths written down where it asks
    crate::instance::write_opened(std::env::var_os("AUDIOCRAFT_OPENED_TO").as_deref(), &paths);
    crate::instance::system_opened(paths);
}

/// `application:openURLs:` added to the class of the delegate winit set, which stays the
/// delegate. Call on the main thread, after the event loop is made and before it runs.
pub fn install() {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let app = NSApplication::sharedApplication(mtm);
    // SAFETY: reading the delegate winit set (None: nothing to add to)
    let Some(delegate) = (unsafe { app.delegate() }) else { return };
    // SAFETY: the delegate is a live object, and its class lives as long as the program
    let class = unsafe { (*(Retained::as_ptr(&delegate) as *const AnyObject)).class() };
    let imp: unsafe extern "C" fn(*mut AnyObject, Sel, *mut AnyObject, *mut NSArray<NSURL>) = open_urls;
    // SAFETY: the method's types (no result; self, the selector and two objects) are the
    // selector's; a class that already answers it keeps its own (then nothing is added)
    let added = unsafe {
        ffi::class_addMethod(
            class as *const _ as *mut ffi::objc_class,
            sel!(application:openURLs:).as_ptr(),
            Some(std::mem::transmute::<unsafe extern "C" fn(*mut AnyObject, Sel, *mut AnyObject, *mut NSArray<NSURL>), unsafe extern "C" fn()>(imp)),
            c"v@:@@".as_ptr(),
        )
    };
    // AppKit looks at what its delegate answers when it is set, and setting the same one again
    // may change nothing: none first, then winit's again (its event loop keeps it alive; ISSUES
    // #878)
    if Bool::from_raw(added).as_bool() {
        app.setDelegate(None);
        app.setDelegate(Some(&delegate));
    }
}
