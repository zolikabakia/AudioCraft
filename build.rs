//! Put the bundled FFmpeg and its licence beside the built program so decoding works from any
//! folder, and give every build the AudioCraft icon: inside the Windows .exe (a resource the
//! MSVC linker takes directly) and as PNG / ICO / ICNS / .desktop files beside the program for
//! Linux and macOS packages.

#[path = "src/icon.rs"]
mod icon;
#[path = "src/buildcopy.rs"]
mod buildcopy;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn copy_if_changed(source: &Path, target: &Path) {
    // the same bytes, not only the same size (REVIEW item 180)
    if !buildcopy::copy_if_changed(source, target) {
        // A stale copy is not fatal: the source tree still contains the decoder.
        println!(
            "cargo:warning=could not place {} beside the executable",
            source.display()
        );
    }
}

/// Write the icon files into `dir` and, for Windows (MSVC) builds, link the icon into the .exe.
fn icons(dir: &std::path::Path) {
    println!("cargo:rerun-if-changed=src/icon.rs");
    let _ = fs::write(dir.join("audiocraft.png"), icon::png(256));
    let _ = fs::write(dir.join("audiocraft.ico"), icon::ico());
    let _ = fs::write(dir.join("audiocraft.icns"), icon::icns());
    let _ = fs::write(dir.join("audiocraft.desktop"), icon::DESKTOP);
    // the icon theme's sizes, laid out as a Linux desktop finds them (install.sh copies the
    // tree into ~/.local/share/icons)
    for size in icon::THEME_SIZES {
        let apps = dir.join(format!("icons/hicolor/{size}x{size}/apps"));
        if fs::create_dir_all(&apps).is_ok() {
            let _ = fs::write(apps.join(format!("{}.png", icon::APP_ID)), icon::png(size));
        }
    }
    let windows = env::var("CARGO_CFG_TARGET_OS")
        .map(|o| o == "windows")
        .unwrap_or(false);
    let msvc = env::var("CARGO_CFG_TARGET_ENV")
        .map(|e| e == "msvc")
        .unwrap_or(false);
    if windows && msvc
        && let Ok(out) = env::var("OUT_DIR") {
            let res = std::path::PathBuf::from(out).join("audiocraft-icon.res");
            if fs::write(&res, icon::windows_res()).is_ok() {
                println!("cargo:rustc-link-arg-bins={}", res.display());
            }
        }
}

/// The profile folder (`target/release`, `target/debug`) the program is built into: the parent
/// of the nearest folder named `build` above the build script's OUT_DIR.
fn profile_dir(out_dir: &Path) -> Option<PathBuf> {
    out_dir
        .ancestors()
        .skip(1)
        .find(|p| p.file_name().is_some_and(|n| n == "build"))
        .and_then(|b| b.parent())
        .map(|p| p.to_path_buf())
}

fn main() {
    // both names: Linux and macOS copy `ffmpeg` (REVIEW item 180). Only files that exist are
    // watched: Cargo takes a missing one as changed, and the script ran again on every build,
    // reading the 138 MB ffmpeg.exe each time (ISSUES #570). The folder they live in is watched
    // too, so a binary added later (or one removed) still runs it again.
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for file in [
        "vendor/ffmpeg/bin/ffmpeg.exe",
        "vendor/ffmpeg/bin/ffmpeg",
        "vendor/ffmpeg/LICENSE.txt",
        "vendor/ffmpeg/COPYING.GPLv3.txt",
        "vendor/ffmpeg/NOTICE.md",
    ] {
        if here.join(file).exists() {
            println!("cargo:rerun-if-changed={file}");
        }
    }
    if let Some(dir) = ["vendor/ffmpeg/bin", "vendor/ffmpeg"].into_iter().find(|d| here.join(d).is_dir()) {
        println!("cargo:rerun-if-changed={dir}");
    }
    println!("cargo:rerun-if-changed=build.rs");

    let Ok(out_dir) = env::var("OUT_DIR") else {
        return;
    };
    // OUT_DIR is <target>/<profile>/build/<crate>-<hash>/out (Cargo 1.99) or
    // <target>/<profile>/build/<crate>/<hash>/out (newer Cargo, as on Fedora): the profile folder
    // is the parent of the nearest `build` folder above it (counting three folders up put the
    // icons into build/ with the newer layout, and the Linux packages went without them)
    let Some(profile) = profile_dir(&PathBuf::from(out_dir)) else {
        return;
    };
    icons(&profile);
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("vendor/ffmpeg");
    // the machine the program is built for, not the one running this script: a Linux build
    // made on Windows gets `ffmpeg`, not `ffmpeg.exe` (REVIEW item 436)
    let for_windows = env::var("CARGO_CFG_TARGET_OS").is_ok_and(|o| o == "windows");
    let name = if for_windows {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    let exe = root.join("bin").join(name);
    if !exe.is_file() {
        return;
    }
    let target_root = profile.join("vendor/ffmpeg");
    let bin_dir = target_root.join("bin");
    if fs::create_dir_all(&bin_dir).is_err() {
        return;
    }
    copy_if_changed(&exe, &bin_dir.join(name));
    for file in ["LICENSE.txt", "COPYING.GPLv3.txt", "NOTICE.md"] {
        let source = root.join(file);
        if source.is_file() {
            copy_if_changed(&source, &target_root.join(file));
        }
    }
}
