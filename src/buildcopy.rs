//! A file copied into the build folder only when it changed: shared by `build.rs` (the bundled
//! FFmpeg and its notices) and the tests.

use std::fs;
use std::path::Path;

/// Whether `target` already holds what `source` holds: the same size and the same bytes (a size
/// alone kept an older FFmpeg of the same size; REVIEW item 180).
pub fn same_file_content(source: &Path, target: &Path) -> bool {
    let same_size = fs::metadata(source)
        .and_then(|s| fs::metadata(target).map(|t| s.len() == t.len()))
        .unwrap_or(false);
    same_size && matches!((fs::read(source), fs::read(target)), (Ok(a), Ok(b)) if a == b)
}

/// Copy `source` over `target` unless it holds the same already. False when the copy failed.
pub fn copy_if_changed(source: &Path, target: &Path) -> bool {
    same_file_content(source, target) || fs::copy(source, target).is_ok()
}
