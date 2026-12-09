//! Tests written while verifying fixes whose own tests could not fail (ISSUES.md #622).

/// ISSUES.md #390, at a level that lets set_automation run: a lane with a NaN range is refused
/// for its range, and never panics.
#[test]
fn v390_set_automation_on_a_nan_range_is_refused_for_its_range() {
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.prefs.mcp_level = 2;
    let mut sess = crate::session::Session::new("S", 48000, 1);
    sess.tracks[0].auto.param_mut("rack.in", "Odd", "", f32::NAN, f32::NAN);
    h.app.session = Some(sess);
    let ctx = h.ctx.clone();
    let args = serde_json::json!({"track": 0, "param": "rack.in", "keyframes": [[0.0, 1.0], [1.0, 2.0]]});
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| h.app.mcp_call("set_automation", &args, &ctx)));
    let e = r.expect("never a panic").expect_err("refused");
    assert!(e.contains("range"), "refused for its range: {e}");
}

/// ISSUES.md #493, at a level that lets set_effect run: a clip index that is no whole number is
/// refused for that, and the track's rack is left alone.
#[test]
fn v493_a_clip_that_is_no_whole_number_is_refused_for_that() {
    let mut h = crate::tests_app::Harness::new(false, true);
    h.app.prefs.mcp_level = 2;
    let mut s = crate::session::Session::new("S", 48000, 1);
    s.tracks[0].rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::Amplify { gain_db: 0.0 })];
    h.app.session = Some(s);
    let ctx = h.ctx.clone();
    for clip in [serde_json::json!(1.0), serde_json::json!("1"), serde_json::json!(-1)] {
        let args = serde_json::json!({"track": 0, "clip": clip, "slot": 0, "param": "gain_db", "value": -20});
        let e = h.app.mcp_call("set_effect", &args, &ctx).expect_err("refused");
        assert!(e.contains("whole number"), "clip {clip}: {e}");
    }
    let rack = &h.app.session.as_ref().unwrap().tracks[0].rack;
    assert_eq!(rack[0].effect, crate::dsp::Effect::Amplify { gain_db: 0.0 }, "the track's rack is unchanged");
}

/// ISSUES.md #372, crossing the loop point: a zero-length loop never holds one sample on every
/// frame after it.
#[test]
fn v372_crossing_a_zero_length_loop_holds_no_sample() {
    use crate::engine::{Shared, Source};
    let d = std::sync::Arc::new(crate::dsp::gen_tone(48_000, 1, 2.0, 440.0, crate::dsp::Wave::Sine, -6.0));
    let mut sh = Shared::new();
    sh.out_rate = 48_000;
    sh.source = Source::File(d);
    sh.pos = 0.995;
    sh.end = 1.0003;
    sh.loop_start = 1.0003;
    sh.looping = true;
    sh.playing = true;
    sh.render(1024);
    let tail = &sh.scratch[0][700..1024];
    let held = tail.windows(2).all(|w| (w[0] - w[1]).abs() < 1e-6) && tail[0].abs() > 1e-3;
    assert!(!held, "one sample held after the loop point: {}", tail[0]);
}

/// ISSUES.md #448: Match Loudness reads its kept measurement while the audio is unchanged: a
/// value planted in the cache is shown, not measured over again on the next frames.
#[test]
fn v448_match_loudness_uses_its_kept_measurement() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let d = crate::dsp::gen_tone(48_000, 2, 1.0, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("t.wav".into(), None, d, 16, false, "test");
    h.app.ws.layout.show(crate::workspace::PanelId::MatchLoudness);
    h.frames(3);
    let (key, _) = h.app.extra.loudness_cache.get(&id).copied().expect("measured");
    let planted = (-42.5f32, -41.5f32, -40.5f32);
    h.app.extra.loudness_cache.insert(id, (key, planted));
    h.frames(3);
    assert_eq!(h.app.extra.loudness_cache.get(&id).copied(), Some((key, planted)), "kept, not measured again");
}

/// ISSUES.md #550: Select Inverse clicked in the Waveform right-click menu inverts the spectral
/// selection (the menu, not a queued command).
#[test]
fn v550_select_inverse_clicked_in_the_menu_inverts() {
    let mut h = crate::tests_app::Harness::new(false, false);
    let d = crate::dsp::gen_tone(48_000, 1, 2.0, 440.0, crate::dsp::Wave::Sine, -12.0);
    let id = h.app.add_file("t.wav".into(), None, d, 16, false, "test");
    h.app.current = Some(id);
    h.app.switch_mode(crate::app::Mode::Waveform);
    let sel = crate::spectral::SpecShape::Rect { t0: 0.5, t1: 1.0, f0: 1000.0, f1: 2000.0 };
    h.app.file_mut(id).unwrap().spec_sel = Some(sel.clone());
    h.frames(3);
    let at = h.app.extra.editor_rect.center();
    let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed, modifiers: Default::default() };
    h.frames_with(1, vec![egui::Event::PointerMoved(at), press(true)]);
    h.frames_with(2, vec![press(false)]);
    let item = crate::tests_app::find_named(&mut h, "Select Inverse").expect("the menu shows Select Inverse");
    h.click(item.center());
    h.frames(3);
    let now = h.app.file(id).unwrap().spec_sel.clone();
    assert!(now.is_some() && now != Some(sel), "the selection is inverted: {now:?}");
}
