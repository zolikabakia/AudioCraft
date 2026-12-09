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
