//! macOS: the files Finder asks AudioCraft to open (Open With, a file dropped on the Dock icon, a
//! launch from Finder) come as an Apple Event, not as arguments: an application delegate of
//! AudioCraft's own takes them and hands them to `instance::system_opened`, and the next frame
//! opens them (ISSUES #164, #624). winit registers no delegate of its own (see its
//! `platform::macos`), so this one is set right after the event loop is made, before it runs: a
//! launch from Finder hands its files over during the launch.

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{ClassType, DeclaredClass, declare_class, msg_send_id, mutability};
use objc2_app_kit::{NSApplication, NSApplicationDelegate};
use objc2_foundation::{MainThreadMarker, NSArray, NSObject, NSObjectProtocol, NSURL};

declare_class!(
    struct OpenFiles;

    unsafe impl ClassType for OpenFiles {
        type Super = NSObject;
        type Mutability = mutability::MainThreadOnly;
        const NAME: &'static str = "AudioCraftOpenFiles";
    }

    impl DeclaredClass for OpenFiles {}

    unsafe impl NSObjectProtocol for OpenFiles {}

    unsafe impl NSApplicationDelegate for OpenFiles {
        #[method(application:openURLs:)]
        fn application_open_urls(&self, _application: &NSApplication, urls: &NSArray<NSURL>) {
            // SAFETY: `path` reads a file URL's path (None for other kinds of URL)
            let paths = urls.iter().filter_map(|u| unsafe { u.path() }).map(|p| std::path::PathBuf::from(p.to_string())).collect();
            crate::instance::system_opened(paths);
        }
    }
);

/// The delegate set on the shared application. Call on the main thread, after the event loop is
/// made and before it runs.
pub fn install() {
    let Some(mtm) = MainThreadMarker::new() else { return };
    // SAFETY: a plain NSObject subclass with no instance variables, made on the main thread
    let delegate: Retained<OpenFiles> = unsafe { msg_send_id![super(mtm.alloc().set_ivars(())), init] };
    NSApplication::sharedApplication(mtm).setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    // the application keeps only a weak reference: the delegate lives as long as the program
    std::mem::forget(delegate);
}
