//! Packs the files to install (the folder named by AC_PAYLOAD) into one compressed payload the
//! installer carries, takes the version from its `version.txt`, and gives the installer the
//! AudioCraft icon.
//!
//! Payload format: for each file, its relative path (u16 length, UTF-8), its size (u64) and
//! its deflate-compressed bytes (u64 length, then the bytes); all numbers little-endian.

#[path = "../src/icon.rs"]
#[allow(dead_code)]
mod icon;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn files(dir: &Path, base: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            files(&p, base, out);
        } else {
            out.push(p);
        }
    }
}

fn main() {
    println!("cargo:rerun-if-env-changed=AC_PAYLOAD");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    let mut payload = Vec::new();
    let mut version = "dev".to_string();
    if let Ok(dir) = env::var("AC_PAYLOAD") {
        let dir = PathBuf::from(dir);
        println!("cargo:rerun-if-changed={}", dir.display());
        if let Ok(v) = fs::read_to_string(dir.join("version.txt")) {
            version = v.trim().to_string();
        }
        let mut list = Vec::new();
        files(&dir, &dir, &mut list);
        assert!(
            list.iter().any(|p| p.strip_prefix(&dir).is_ok_and(|r| r == std::path::Path::new("audiocraft.exe"))),
            "the payload folder {} has no audiocraft.exe",
            dir.display()
        );
        for p in list {
            let rel = p.strip_prefix(&dir).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            if rel == "version.txt" {
                continue;
            }
            // a file that can't be read stops the build: packed empty, a 0-byte audiocraft.exe
            // was installed (REVIEW item 167)
            let data = fs::read(&p).unwrap_or_else(|e| panic!("cannot read {} for the installer: {e}", p.display()));
            let packed = miniz_oxide::deflate::compress_to_vec(&data, 6);
            payload.extend_from_slice(&(rel.len() as u16).to_le_bytes());
            payload.extend_from_slice(rel.as_bytes());
            payload.extend_from_slice(&(data.len() as u64).to_le_bytes());
            payload.extend_from_slice(&(packed.len() as u64).to_le_bytes());
            payload.extend_from_slice(&packed);
            println!("cargo:rerun-if-changed={}", p.display());
        }
    }
    fs::write(out_dir.join("payload.bin"), &payload).expect("the payload is written");
    println!("cargo:rustc-env=AC_VERSION={version}");

    // the AudioCraft icon inside the installer .exe (MSVC links the resource directly)
    let windows = env::var("CARGO_CFG_TARGET_OS").map(|o| o == "windows").unwrap_or(false);
    let msvc = env::var("CARGO_CFG_TARGET_ENV").map(|e| e == "msvc").unwrap_or(false);
    if windows && msvc {
        let res = out_dir.join("setup-icon.res");
        if fs::write(&res, icon::windows_res()).is_ok() {
            println!("cargo:rustc-link-arg-bins={}", res.display());
        }
    }
}
