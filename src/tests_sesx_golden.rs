//! What the `.sesx` reader makes of a session file, pinned so a change of XML library keeps it.
//!
//! `tests/fixtures/rich.sesx` is a session AudioCraft exported (the demo session with an effect
//! rack, track settings, clip fades and envelopes, markers and odd characters), then edited by
//! hand to add what other writers do: a byte-order mark, comments, a character reference, CDATA,
//! tags in other letter case and spaces around a number. `tests/golden/rich-sesx.json` is what
//! the reader made of it with the XML library used before craft-xml (roxmltree).
//! `AUDIOCRAFT_WRITE_GOLDEN=sesx` rewrites it.

use std::path::{Path, PathBuf};

fn here(p: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(p)
}

fn imported(p: &Path) -> serde_json::Value {
    let (mut s, files) = crate::sesx::import(p).expect("the fixture imports");
    // where the fixture sits differs between machines
    s.path = None;
    let dir = p.parent().unwrap_or(p);
    let files: Vec<String> = files
        .iter()
        .map(|f| f.strip_prefix(dir).unwrap_or(f).to_string_lossy().replace('\\', "/"))
        .collect();
    serde_json::json!({"session": s, "files": files})
}

#[test]
fn a_session_file_reads_as_recorded() {
    let now = imported(&here("tests/fixtures/rich.sesx"));
    let golden = here("tests/golden/rich-sesx.json");
    if crate::tests_dsp_golden::writes_golden("sesx") {
        std::fs::write(&golden, serde_json::to_string_pretty(&now).unwrap_or_default()).expect("write golden");
        eprintln!("wrote the golden file {}", golden.display());
        return;
    }
    let want: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&golden).expect("golden file")).expect("golden json");
    assert_eq!(now, want);
    // the hand-edited parts were read
    let s = &now["session"];
    assert_eq!(s["name"], "Rich & <Odd> \"Session\"");
    assert_eq!(s["rate"], 48000);
    assert_eq!(s["tracks"].as_array().map(|t| t.len()), Some(4), "the upper-case track too");
    assert_eq!(s["tracks"][1]["name"], "Beat é");
    assert_eq!(s["markers"][0]["name"], "Verse");
}

/// Damaged files are refused with a message, never half read.
#[test]
fn damaged_session_files_are_refused() {
    let dir = std::env::temp_dir().join(format!("audiocraft-sesx-bad-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let good = std::fs::read_to_string(here("tests/fixtures/rich.sesx")).expect("fixture");
    let cut = good.len() * 2 / 3;
    let cases = [
        ("truncated", good[..good.char_indices().map(|(i, _)| i).take_while(|i| *i <= cut).last().unwrap_or(0)].to_string()),
        ("mismatched end tag", good.replacen("</tracks>", "</track>", 1)),
        ("two roots", format!("{good}<sesx/>")),
        ("unknown entity", good.replacen("Rich &amp;", "Rich &bogus;", 1)),
        ("not XML", "this is not a session".to_string()),
        ("empty", String::new()),
    ];
    for (what, text) in cases {
        let p = dir.join("bad.sesx");
        std::fs::write(&p, text).expect("write");
        assert!(crate::sesx::import(&p).is_err(), "{what} is refused");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
