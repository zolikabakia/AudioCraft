//! Track groups, round one (1.2.0): through the Harness with real pointer events where it is
//! about the mouse, on the session where it is about data and sound.

use crate::app::Dialog;
use crate::session::{Clip, Session};
use crate::tests_app::{Harness, border_session, ctrl_z, drag_path, hist_labels, logical_key, primary, track_heights};
use crate::tgroups::{GROUP_HEAD_H, GROUP_INDENT, TrackDrop, rows, track_drop};
use egui::{Pos2, Rect, pos2, vec2};

const PLAIN: (bool, bool, bool) = (false, false, false);

fn sess(h: &Harness) -> &Session {
    h.app.session.as_ref().unwrap()
}

fn ids(h: &Harness) -> Vec<u64> {
    sess(h).tracks.iter().map(|t| t.id).collect()
}

/// `n` plain tracks (64 high), the tracks at `members` grouped; then `tweak`. The group's id.
fn grouped(n: usize, members: &[usize], tweak: impl FnOnce(&mut Session)) -> (Harness, u64) {
    let h = border_session(&vec![PLAIN; n], |s| {
        let ids: Vec<u64> = members.iter().map(|&i| s.tracks[i].id).collect();
        s.group_tracks(&ids);
        tweak(s);
    });
    let g = sess(&h).track_groups[0].id;
    (h, g)
}

/// The left edge of the track headers, the lanes, and the y of the first row's top.
fn geo(h: &Harness) -> (f32, Rect, f32) {
    let (lanes, _, _) = h.app.multi_drag.geom.clone().expect("layout");
    (lanes.left() - h.app.prefs.track_header_w, lanes, lanes.top() - h.app.multi_drag.scroll_y)
}

/// Group `gi`'s header row on screen.
fn group_row(h: &Harness, gi: usize) -> Rect {
    let (left, lanes, base) = geo(h);
    let r = rows(sess(h));
    let row = r.rows[r.group_row[gi]];
    Rect::from_min_max(pos2(left, base + row.top), pos2(lanes.right(), base + row.bottom()))
}

/// Track `ti`'s row on screen.
fn track_row(h: &Harness, ti: usize) -> Rect {
    let (left, lanes, base) = geo(h);
    let r = rows(sess(h));
    let row = *r.track(ti).unwrap();
    Rect::from_min_max(pos2(left, base + row.top), pos2(lanes.right(), base + row.bottom()))
}

/// The middle of the colour strip of track `ti` (set in for a group's member).
fn track_strip(h: &Harness, ti: usize) -> Pos2 {
    let r = track_row(h, ti);
    let indent = rows(sess(h)).track(ti).unwrap().indent;
    pos2(r.left() + indent + 5.0, r.top() + 12.0)
}

/// A bare spot of track `ti`'s header (under its controls): a click there picks the track.
fn head_spot(h: &Harness, ti: usize) -> Pos2 {
    let r = track_row(h, ti);
    let indent = rows(sess(h)).track(ti).unwrap().indent;
    pos2(r.left() + indent + 40.0, r.bottom() - 6.0)
}

/// The fold arrow of group `gi`.
fn fold_arrow(h: &Harness, gi: usize) -> Pos2 {
    let r = group_row(h, gi);
    pos2(r.left() + crate::ui_multi::COLOR_STRIP_W + 5.0 + 8.0, r.center().y)
}

/// A letter button ("M", "S") on group `gi`'s header, as painted.
fn header_button(h: &mut Harness, gi: usize, letter: &str) -> Pos2 {
    let row = group_row(h, gi);
    let (_, lanes, _) = geo(h);
    h.frames(1);
    h.painted_texts()
        .into_iter()
        .find(|(t, r)| t == letter && row.contains(r.center()) && r.center().x < lanes.left())
        .map(|(_, r)| r.center())
        .unwrap_or_else(|| panic!("the group header's {letter} button"))
}

fn press_keys(h: &mut Harness, k: egui::Key, m: egui::Modifiers) {
    h.frames_with(2, vec![egui::Event::ModifiersChanged(m), logical_key(k, m, true)]);
    h.frames_with(1, vec![egui::Event::ModifiersChanged(Default::default())]);
}

/// Group Tracks: the picked tracks (scattered ones come together at the first one's place, in
/// their order), or the current track when none is picked; from the command and from
/// Ctrl+Shift+G; one undo step each, undone and redone.
#[test]
fn group_tracks_from_the_command_and_the_shortcut() {
    let mut h = border_session(&[PLAIN; 5], |s| s.selected_track = 0);
    let before = ids(&h);
    {
        let s = h.app.session.as_mut().unwrap();
        s.picked_tracks = vec![before[3], before[1]];
    }
    let ctx = h.ctx.clone();
    h.app.exec("track.group", &ctx).expect("groups");
    let after = ids(&h);
    assert_eq!(after, vec![before[0], before[1], before[3], before[2], before[4]], "together at the first one's place");
    let g = sess(&h).track_groups[0].id;
    assert_eq!(sess(&h).group_members(g), 1..3);
    assert_eq!(hist_labels(&h).last().map(String::as_str), Some("Group Tracks"));
    ctrl_z(&mut h);
    h.frames(2);
    assert!(sess(&h).track_groups.is_empty() && ids(&h) == before, "undo takes the group away");
    h.app.exec("edit.redo", &ctx).expect("redo");
    assert_eq!(ids(&h), after);
    assert_eq!(sess(&h).track_groups.len(), 1);
    // nothing picked: the current track; from the keyboard
    let mut h = border_session(&[PLAIN; 3], |s| s.selected_track = 2);
    let m = egui::Modifiers::CTRL | egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
    press_keys(&mut h, egui::Key::G, m);
    let s = sess(&h);
    assert_eq!(s.track_groups.len(), 1, "Ctrl+Shift+G grouped");
    assert_eq!(s.group_members(s.track_groups[0].id), 2..3, "the current track");
    assert_eq!(crate::commands::find("track.group").map(|c| c.shortcut), Some("Ctrl+Shift+G"));
}

/// The header row sits above the members, with the group's name; the members' headers are set
/// in by GROUP_INDENT.
#[test]
fn the_header_row_sits_above_its_set_in_members() {
    let (mut h, _) = grouped(4, &[1, 2], |s| {
        for (i, t) in s.tracks.iter_mut().enumerate() {
            t.name = format!("T{i}");
        }
        s.track_groups[0].name = "Drums".into();
    });
    let head = group_row(&h, 0);
    assert_eq!(head.height(), GROUP_HEAD_H);
    assert!((track_row(&h, 1).top() - head.bottom()).abs() < 0.5, "the first member right under it");
    let texts = h.painted_texts();
    let at = |name: &str| texts.iter().find(|(t, _)| t == name).map(|(_, r)| *r).unwrap_or_else(|| panic!("{name} drawn"));
    assert!(head.contains(at("Drums").center()), "the name in the header row");
    let d = at("T1").left() - at("T0").left();
    assert!((d - GROUP_INDENT).abs() < 1.0, "a member's header is set in ({d})");
}

/// The fold arrow folds (the members take no room, their rows nothing) without an undo step; an
/// undo afterwards leaves it folded; Alt+click folds or opens every group.
#[test]
fn folding_is_a_view_change_and_alt_click_does_every_group() {
    let (mut h, g) = grouped(6, &[1, 2], |s| {
        let id4 = s.tracks[4].id;
        let id5 = s.tracks[5].id;
        s.group_tracks(&[id4, id5]);
    });
    let labels = hist_labels(&h);
    let p = fold_arrow(&h, 0);
    h.click(p);
    h.frames(2);
    assert!(sess(&h).track_group(g).unwrap().folded, "the arrow folds");
    assert_eq!(hist_labels(&h), labels, "folding is no undo step");
    for ti in [1, 2] {
        assert!(h.app.multi_drag.clip_places[ti].height() <= 0.0, "a folded member has no row");
    }
    // an edit, then undo: still folded
    let m = header_button(&mut h, 1, "M");
    h.click(m);
    h.frames(2);
    assert_eq!(hist_labels(&h).last().map(String::as_str), Some("Mute Group"));
    ctrl_z(&mut h);
    h.frames(2);
    assert!(sess(&h).track_group(g).unwrap().folded, "undo never unfolds");
    // Alt+click: every group
    let p = fold_arrow(&h, 0);
    h.click_mods(p, egui::Modifiers::ALT);
    h.frames(2);
    assert!(sess(&h).track_groups.iter().all(|g| !g.folded), "Alt+click on a folded arrow opens all");
    let p = fold_arrow(&h, 0);
    h.click_mods(p, egui::Modifiers::ALT);
    h.frames(2);
    assert!(sess(&h).track_groups.iter().all(|g| g.folded), "and folds all");
}

/// The header's M and S act on the whole group (the members keep their own buttons' state);
/// one undo step each, undone and redone.
#[test]
fn the_headers_mute_and_solo_act_on_the_whole_group() {
    let (mut h, g) = grouped(3, &[0, 1], |_| {});
    let ctx = h.ctx.clone();
    for (letter, label) in [("M", "Mute Group"), ("S", "Solo Group")] {
        let p = header_button(&mut h, 0, letter);
        h.click(p);
        h.frames(2);
        let ms = sess(&h).track_mute_solo();
        let on = |i: usize| if letter == "M" { ms[i].0 } else { ms[i].1 };
        assert!(on(0) && on(1) && !on(2), "{letter}: the members, not the others: {ms:?}");
        assert!(sess(&h).tracks.iter().all(|t| !t.mute && !t.solo), "the members keep their own state");
        assert_eq!(hist_labels(&h).last().map(String::as_str), Some(label));
        ctrl_z(&mut h);
        h.frames(2);
        assert_eq!(sess(&h).track_mute_solo(), vec![(false, false); 3], "{letter}: undone");
        h.app.exec("edit.redo", &ctx).expect("redo");
        let gr = sess(&h).track_group(g).unwrap();
        assert!(if letter == "M" { gr.mute } else { gr.solo }, "{letter}: redone");
        ctrl_z(&mut h);
        h.frames(2);
    }
}

/// Typing a new name in the header is one undo step ("Rename Group").
#[test]
fn renaming_in_place_is_one_undo_step() {
    let (mut h, g) = grouped(3, &[0, 1], |_| {});
    let before = hist_labels(&h);
    let r = group_row(&h, 0);
    let p = pos2(r.left() + crate::ui_multi::COLOR_STRIP_W + 5.0 + 16.0 + 3.0 + 30.0, r.center().y);
    h.click(p);
    h.frames_with(1, vec![egui::Event::Text("XY".into())]);
    h.frames(1);
    press_keys(&mut h, egui::Key::Enter, Default::default());
    h.frames(3);
    let name = sess(&h).track_group(g).unwrap().name.clone();
    assert!(name.contains("XY"), "typed in place: {name}");
    let mut want = before.clone();
    want.push("Rename Group".into());
    assert_eq!(hist_labels(&h), want, "one step");
    ctrl_z(&mut h);
    h.frames(2);
    assert_eq!(sess(&h).track_group(g).unwrap().name, "Group 1");
}

/// Colour, Ungroup and Delete Group are one undo step each; Ungroup keeps the tracks; Delete
/// Group asks, keeping the tracks unless told otherwise.
#[test]
fn colour_ungroup_and_delete_group() {
    let (mut h, g) = grouped(4, &[1, 2], |s| s.selected_track = 1);
    let ctx = h.ctx.clone();
    let all = ids(&h);
    h.app.dialog_commit(&Dialog::TrackColor { track: g, color: [1, 2, 3] });
    assert_eq!(sess(&h).track_group(g).unwrap().color, [1, 2, 3]);
    assert_eq!(hist_labels(&h).last().map(String::as_str), Some("Group Color"));
    ctrl_z(&mut h);
    h.frames(2);
    assert_ne!(sess(&h).track_group(g).unwrap().color, [1, 2, 3], "undone");
    h.app.exec("track.ungroup", &ctx).expect("ungroups");
    assert!(sess(&h).track_groups.is_empty() && ids(&h) == all, "the tracks stay");
    assert_eq!(hist_labels(&h).last().map(String::as_str), Some("Ungroup Tracks"));
    ctrl_z(&mut h);
    h.frames(2);
    assert_eq!(sess(&h).group_members(g), 1..3, "undone");
    h.app.session.as_mut().unwrap().selected_track = 1;
    h.app.exec("track.group_delete", &ctx).expect("asks");
    assert!(matches!(h.app.dialog, Some(Dialog::DeleteGroup { group, tracks: false }) if group == g), "asks, keeping the tracks by default");
    h.app.dialog = None;
    h.app.dialog_commit(&Dialog::DeleteGroup { group: g, tracks: false });
    assert!(sess(&h).track_groups.is_empty() && ids(&h) == all, "kept");
    assert_eq!(hist_labels(&h).last().map(String::as_str), Some("Delete Group"));
    ctrl_z(&mut h);
    h.frames(2);
    h.app.dialog_commit(&Dialog::DeleteGroup { group: g, tracks: true });
    assert_eq!(ids(&h), vec![all[0], all[3]], "its tracks went too");
    ctrl_z(&mut h);
    h.frames(2);
    assert_eq!(ids(&h), all, "undone");
    assert_eq!(sess(&h).group_members(g), 1..3);
}

/// Where a dragged track lands: under a group's header, between its members and over the lower
/// half of its last one is inside; above the header and over the next row's upper half is
/// outside; a folded group takes nothing. First and last rows.
#[test]
fn where_a_dragged_track_lands() {
    let mut s = Session::new("t", 48000, 6);
    for t in s.tracks.iter_mut() {
        t.height = 100.0;
    }
    let ids: Vec<u64> = s.tracks.iter().map(|t| t.id).collect();
    let g = s.group_tracks(&ids[2..4]).unwrap();
    let r = rows(&s);
    let hd = GROUP_HEAD_H;
    let at = |y: f32| track_drop(&s, &r, y);
    assert_eq!(at(-50.0), TrackDrop { to: 0, group: None, mark_y: 0.0 }, "above the first row");
    assert_eq!(at(200.0 + hd * 0.25), TrackDrop { to: 2, group: None, mark_y: 200.0 }, "above the header");
    assert_eq!(at(200.0 + hd * 0.75).group, Some(g), "under the header: inside");
    assert_eq!(at(200.0 + hd * 0.75).to, 2);
    assert_eq!(at(200.0 + hd + 80.0), TrackDrop { to: 3, group: Some(g), mark_y: 200.0 + hd + 100.0 }, "between the members");
    assert_eq!(at(200.0 + hd + 180.0), TrackDrop { to: 4, group: Some(g), mark_y: 400.0 + hd }, "lower half of the last member");
    assert_eq!(at(400.0 + hd + 20.0), TrackDrop { to: 4, group: None, mark_y: 400.0 + hd }, "upper half of the next row");
    assert_eq!(at(99_999.0), TrackDrop { to: 6, group: None, mark_y: 600.0 + hd }, "below the last row");
    s.set_group_folded(g, true);
    let r = rows(&s);
    let at = |y: f32| track_drop(&s, &r, y);
    assert_eq!(at(200.0 + hd * 0.75), TrackDrop { to: 4, group: None, mark_y: 200.0 + hd }, "a folded group takes nothing: below it");
    assert_eq!(at(200.0 + hd * 0.25), TrackDrop { to: 2, group: None, mark_y: 200.0 }, "or above it");
    // a group at the very top and one at the very bottom
    let mut s = Session::new("t", 48000, 3);
    let ids: Vec<u64> = s.tracks.iter().map(|t| t.id).collect();
    let g0 = s.group_tracks(&ids[0..1]).unwrap();
    let g2 = s.group_tracks(&ids[2..3]).unwrap();
    let r = rows(&s);
    assert_eq!(track_drop(&s, &r, -5.0).group, None, "above the first header: outside");
    assert_eq!(track_drop(&s, &r, 99_999.0), TrackDrop { to: 3, group: None, mark_y: r.total }, "below the last group: outside");
    assert_eq!(r.rows[0].kind, crate::tgroups::RowKind::Group(0));
    assert!(s.track_group(g0).is_some() && s.track_group(g2).is_some());
}

/// Dragging tracks by their colour strip into a group and out of it, and a group by its header's
/// strip; the drop mark is set in and in the group's colour inside, a plain line outside. The
/// first track and the last place.
#[test]
fn drag_tracks_in_and_out_and_a_whole_group() {
    let (mut h, g) = grouped(6, &[2, 3], |_| {});
    let all = ids(&h);
    // the first track, into the group between its members (with the drop mark on the way)
    let from = track_strip(&h, 0);
    let to = pos2(from.x, track_row(&h, 3).top() + 10.0);
    h.frames_with(1, vec![egui::Event::PointerMoved(from)]);
    h.frames(3);
    h.frames_with(1, vec![primary(from, true)]);
    for k in 1..=20 {
        h.frames_with(1, vec![egui::Event::PointerMoved(from + (to - from) * (k as f32 / 20.0))]);
    }
    let mut raw = h.raw();
    if let Some(c) = h.clock.as_mut() {
        *c += 1.0 / 60.0;
        raw.time = Some(*c);
    }
    let out = h.pass_no_hook(raw);
    let c = sess(&h).track_group(g).unwrap().color;
    let gcol = crate::theme::saturated(egui::Color32::from_rgb(c[0], c[1], c[2]));
    let marked = out.shapes.iter().any(|cs| matches!(&cs.shape, egui::Shape::LineSegment { stroke, .. } if stroke.width == 3.0 && stroke.color == gcol));
    assert!(marked, "the drop mark shows it lands inside (set in, the group's colour)");
    h.frames(5);
    h.frames_with(1, vec![primary(to, false)]);
    h.frames(5);
    assert_eq!(ids(&h), vec![all[1], all[2], all[0], all[3], all[4], all[5]], "between the members");
    assert_eq!(sess(&h).tracks[2].group, Some(g));
    assert_eq!(hist_labels(&h).last().map(String::as_str), Some("Move Track"));
    ctrl_z(&mut h);
    h.frames(3);
    assert_eq!(ids(&h), all, "undone");
    // the last member out, to the very end
    let from = track_strip(&h, 3);
    let below = track_row(&h, 5).bottom() + 20.0;
    drag_path(&mut h, &[from, pos2(from.x, below)]);
    assert_eq!(*ids(&h).last().unwrap(), all[3], "at the end");
    assert_eq!(sess(&h).tracks[5].group, None, "out of the group");
    assert_eq!(sess(&h).group_members(g).len(), 1);
    ctrl_z(&mut h);
    h.frames(3);
    // the whole group, by its header's strip, to the top
    let r = group_row(&h, 0);
    let from = pos2(r.left() + 5.0, r.center().y);
    let top = track_row(&h, 0).top() + 3.0;
    drag_path(&mut h, &[from, pos2(from.x, top)]);
    assert_eq!(ids(&h), vec![all[2], all[3], all[0], all[1], all[4], all[5]], "the group moved first");
    assert_eq!(hist_labels(&h).last().map(String::as_str), Some("Move Group"));
    ctrl_z(&mut h);
    h.frames(3);
    assert_eq!(ids(&h), all, "undone");
}

/// ISSUES #908: a track or a whole group dragged to another place lets the rack's picks go too: they
/// are kept by track place, and another track stands there now.
#[test]
fn issue908_a_dragged_track_or_group_lets_the_rack_picks_go() {
    let (mut h, _) = grouped(6, &[2, 3], |_| {});
    let pick = |h: &mut Harness| h.app.extra.rack_picked = (Some(crate::rack::RackTarget::Track(1)), vec![0, 1]);
    let before = ids(&h);
    let from = track_strip(&h, 0);
    let to = pos2(from.x, track_row(&h, 5).bottom() + 20.0);
    pick(&mut h);
    drag_path(&mut h, &[from, to]);
    assert_ne!(ids(&h), before, "the track moved");
    assert!(h.app.extra.rack_picked.0.is_none(), "a dragged track");
    ctrl_z(&mut h);
    h.frames(3);
    let r = group_row(&h, 0);
    let from = pos2(r.left() + 5.0, r.center().y);
    let to = pos2(from.x, track_row(&h, 0).top() + 3.0);
    pick(&mut h);
    drag_path(&mut h, &[from, to]);
    assert_ne!(ids(&h), before, "the group moved");
    assert!(h.app.extra.rack_picked.0.is_none(), "a dragged group");
}

/// A folded group's members take no clicks, clip hits, border drags or surprise picks: their
/// selected clips are let go when it folds, a click where a clip would be picks nothing, the
/// header's lower edge resizes nothing, Shift+click across picks only tracks on screen, a click
/// on its header picks none of them, and Move Track Up/Down does not move them unseen.
#[test]
fn folded_rows_take_no_clicks_hits_or_picks() {
    let (mut h, g) = grouped(4, &[1, 2], |s| {
        let id = s.id();
        s.tracks[1].clips.push(Clip::test(id, 1, 0.0, 30.0));
        s.selected_clips = vec![id];
        s.selected_clip = Some(id);
        s.selected_track = 1;
    });
    let ctx = h.ctx.clone();
    h.app.exec("track.group_fold", &ctx).expect("folds");
    h.frames(2);
    assert!(sess(&h).selected_clips.is_empty() && sess(&h).selected_clip.is_none(), "its clips leave the selection");
    assert!(h.app.multi_drag.lane_places[1].is_none() && h.app.multi_drag.clip_places[1].height() <= 0.0);
    let head = group_row(&h, 0);
    let (_, lanes, _) = geo(&h);
    // its clip's rectangle would sit at the header's lower edge, without height
    for dy in [-17.0, -2.0, -1.0, 0.0, 1.0, 2.0] {
        h.click(pos2(lanes.left() + 40.0, head.bottom() + dy));
        h.frames(2);
        let s = sess(&h);
        assert!(s.selected_clips.is_empty() && s.selected_clip.is_none(), "a click {dy} from the header's lower edge picks no hidden clip");
    }
    let heights = track_heights(&h);
    let edge = pos2(lanes.left() + 200.0, head.bottom());
    drag_path(&mut h, &[edge, edge + vec2(0.0, 30.0)]);
    assert_eq!(track_heights(&h), heights, "no member's border under the header");
    // Shift+click from the first track to the last: the folded ones stay unpicked
    h.click(head_spot(&h, 0));
    h.click_mods(head_spot(&h, 3), egui::Modifiers::SHIFT);
    h.frames(2);
    let picked = sess(&h).picked_tracks.clone();
    let all = ids(&h);
    assert!(picked.contains(&all[0]) && picked.contains(&all[3]), "{picked:?}");
    assert!(!picked.contains(&all[1]) && !picked.contains(&all[2]), "no folded track picked: {picked:?}");
    // a click on the folded header picks none of its tracks
    h.click(pos2(head.left() + 120.0, head.bottom() - 3.0));
    h.frames(2);
    assert!(sess(&h).picked_tracks.is_empty(), "{:?}", sess(&h).picked_tracks);
    assert_eq!(sess(&h).selected_track, 1, "its first track is the current one (for the group commands)");
    assert!(h.app.exec("track.move_down", &ctx).is_err(), "a folded track is not moved unseen");
    assert_eq!(ids(&h), all);
    assert!(sess(&h).track_group(g).unwrap().folded);
}

/// 1.3.0: Delete Track, Clear Automation and Select the Track's Clips refuse a current track that
/// is folded out of sight (Delete Track took it unseen), and change nothing.
#[test]
fn commands_on_a_folded_current_track_change_nothing_unseen() {
    let (mut h, _) = grouped(3, &[1, 2], |s| {
        let id = s.id();
        s.tracks[1].clips.push(Clip::test(id, 1, 0.0, 2.0));
        s.tracks[1].vol_env = vec![(0.0, -3.0)];
        s.selected_track = 1;
    });
    let ctx = h.ctx.clone();
    h.app.exec("track.group_fold", &ctx).expect("folds");
    let (all, labels) = (ids(&h), hist_labels(&h));
    for cmd in ["track.delete", "track.automation_clear", "edit.select_track_clips"] {
        let r = h.app.exec(cmd, &ctx);
        assert!(r.as_ref().is_err_and(|e| e.contains("open the group first")), "{cmd}: {r:?}");
    }
    assert_eq!(ids(&h), all, "no track deleted");
    assert_eq!(sess(&h).tracks[1].vol_env, vec![(0.0, -3.0)], "the automation stays");
    assert!(sess(&h).selected_clips.is_empty(), "no hidden clip selected");
    assert_eq!(hist_labels(&h), labels);
    // open, they work again
    h.app.exec("track.group_fold", &ctx).expect("opens");
    h.app.exec("track.delete", &ctx).expect("deletes");
    assert_eq!(ids(&h).len(), 2);
}

fn temp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("audiocraft-groups-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let _ = std::fs::create_dir_all(&d);
    d
}

fn saved(s: Session, path: &std::path::Path) -> serde_json::Value {
    let mut h = Harness::new(false, true);
    h.app.session = Some(s);
    h.app.session.as_mut().unwrap().path = Some(path.to_path_buf());
    h.app.save_session(false);
    serde_json::from_str(&std::fs::read_to_string(path).expect("saved")).expect("json")
}

fn loaded(path: &std::path::Path) -> Harness {
    let mut h = Harness::new(false, false);
    h.app.try_load_session(path).expect("opens");
    h
}

/// Saved and opened again: the groups with their names, colours, folding, mute and solo; the
/// id counter past them. A session without groups is written as before (no new keys); a file
/// from 1.1.0 opens with every track; what 1.1.0 (its track's fields: `Track110`) reads of a grouped file is every
/// track; a damaged file is repaired.
#[test]
fn session_files_keep_groups_and_older_ones_open() {
    let d = temp("files");
    let p = d.join("g.acsession");
    let mut s = Session::new("G", 48000, 4);
    let ids: Vec<u64> = s.tracks.iter().map(|t| t.id).collect();
    let g = s.group_tracks(&ids[1..3]).unwrap();
    {
        let gm = s.track_group_mut(g).unwrap();
        gm.name = "Drums".into();
        gm.color = [9, 8, 7];
        gm.mute = true;
        gm.folded = true;
    }
    let v = saved(s.clone(), &p);
    assert!(v["track_groups"].is_array(), "written");
    let h = loaded(&p);
    let o = sess(&h);
    assert_eq!(o.track_groups, s.track_groups, "the groups as they were (folded too)");
    assert_eq!(o.tracks.iter().map(|t| t.group).collect::<Vec<_>>(), s.tracks.iter().map(|t| t.group).collect::<Vec<_>>());
    assert!(o.clone().id() > g, "the id counter counts the groups");
    // without groups: no new keys
    let plain = saved(Session::new("P", 48000, 2), &d.join("p.acsession"));
    assert!(plain.get("track_groups").is_none(), "no track_groups key");
    assert!(plain["tracks"].as_array().unwrap().iter().all(|t| t.get("group").is_none()), "no group key");
    // a file from 1.1.0 (no such keys): every track, no group
    let mut old = v.clone();
    old.as_object_mut().unwrap().remove("track_groups");
    for t in old["tracks"].as_array_mut().unwrap() {
        t.as_object_mut().unwrap().remove("group");
    }
    let p11 = d.join("old.acsession");
    std::fs::write(&p11, serde_json::to_string(&old).unwrap()).unwrap();
    let h = loaded(&p11);
    assert_eq!(sess(&h).tracks.len(), 4);
    assert!(sess(&h).track_groups.is_empty() && sess(&h).tracks.iter().all(|t| t.group.is_none()));
    // what an older version reads of a grouped file: its tracks, the new fields ignored
    let read: Vec<Track110> = serde_json::from_value(v["tracks"].clone()).expect("1.1.0 reads it");
    assert_eq!(serde_json::to_value(&read).unwrap(), old["tracks"], "all of every track but its group");
    // damaged: a repeated group id, an unknown one on a track, members apart, a wild id
    let mut bad = v.clone();
    let mut g2 = bad["track_groups"][0].clone();
    g2["name"] = "Twin".into();
    bad["track_groups"].as_array_mut().unwrap().push(g2);
    let mut wild = bad["track_groups"][0].clone();
    wild["id"] = serde_json::json!(u64::MAX);
    bad["track_groups"].as_array_mut().unwrap().push(wild);
    bad["tracks"][3]["group"] = serde_json::json!(g);
    bad["tracks"][2]["group"] = serde_json::json!(424242u64);
    bad["tracks"][0]["group"] = serde_json::json!(u64::MAX);
    let pb = d.join("bad.acsession");
    std::fs::write(&pb, serde_json::to_string(&bad).unwrap()).unwrap();
    let h = loaded(&pb);
    let o = sess(&h);
    assert_eq!(o.tracks.len(), 4, "every track");
    for gr in &o.track_groups {
        let m = o.group_members(gr.id);
        assert!(!m.is_empty() && o.tracks.iter().filter(|t| t.group == Some(gr.id)).count() == m.len(), "whole: {:?}", o.track_groups);
        assert!(gr.id <= crate::session::MAX_ID);
    }
    assert_eq!(o.track_groups.iter().filter(|x| x.id == g).count(), 1, "one group per id");
    let _ = std::fs::remove_dir_all(&d);
}

/// Every mute/solo combination of a group plays as if each member had it on, through busses and
/// sends: a group of tracks, a group holding the bus, a group of a track routed to the bus and a
/// track sending to it.
#[test]
fn group_mute_and_solo_play_as_the_members_would() {
    let base = || {
        let mut s = Session::new("t", 48000, 5);
        let bus = s.tracks[3].id;
        s.tracks[3].bus = true;
        s.tracks[2].io.output = Session::bus_name_for(bus);
        s.tracks[4].send.on = true;
        s.tracks[4].send.target = Session::bus_name_for(bus);
        s
    };
    let flags = |s: &Session| -> Vec<(bool, bool)> { s.snapshot(&|_| None).tracks.iter().map(|t| (t.audible, t.send_only)).collect() };
    let mut cases = 0;
    for members in [vec![0usize, 1], vec![3], vec![2, 4], vec![0, 3]] {
        for own in 0..4u8 {
            for (gm, gs) in [(false, false), (true, false), (false, true), (true, true)] {
                let mut s = base();
                s.tracks[0].mute = own & 1 != 0;
                s.tracks[1].solo = own & 2 != 0;
                let mut want = s.clone();
                for &i in &members {
                    want.tracks[i].mute |= gm;
                    want.tracks[i].solo |= gs;
                }
                let ids: Vec<u64> = members.iter().map(|&i| s.tracks[i].id).collect();
                let g = s.group_tracks(&ids).unwrap();
                // grouping moved them together: compare track by track by id
                {
                    let gr = s.track_group_mut(g).unwrap();
                    gr.mute = gm;
                    gr.solo = gs;
                }
                let got = flags(&s);
                let w = flags(&want);
                for (i, t) in s.tracks.iter().enumerate() {
                    let j = want.tracks.iter().position(|x| x.id == t.id).unwrap();
                    assert_eq!(got[i], w[j], "members {members:?}, own {own}, group m{gm} s{gs}: track {j}");
                }
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 64);
}

/// The sound of a session without groups, of the same session with a group whose Mute and Solo
/// are off, and folded: bit for bit the same (by hash), and that hash as recorded before groups.
#[test]
fn a_quiet_group_renders_bit_exact() {
    let rate = 48000u32;
    let mut d = crate::audio::AudioData::new(rate, 1, rate as usize / 2);
    for (i, v) in d.ch[0].iter_mut().enumerate() {
        *v = 0.3 * (2.0 * std::f32::consts::PI * 330.0 * i as f32 / rate as f32).sin();
    }
    let data = std::sync::Arc::new(d);
    let make = || {
        let mut s = Session::new("t", rate, 4);
        for (k, t) in s.tracks.iter_mut().enumerate() {
            let mut c = Clip::test(100 + k as u64, 1, 0.01 * k as f64, 0.4);
            c.gain_db = -3.0 * k as f32;
            t.clips.push(c);
            t.pan = -0.5 + 0.3 * k as f32;
        }
        let bus = s.tracks[3].id;
        s.tracks[3].bus = true;
        s.tracks[3].clips.clear();
        s.tracks[1].send.on = true;
        s.tracks[1].send.target = Session::bus_name_for(bus);
        s.tracks[2].io.output = Session::bus_name_for(bus);
        s
    };
    let hash = |s: &Session| -> u64 {
        use std::hash::{Hash, Hasher};
        let mix = s.snapshot(&|_| Some(data.clone()));
        let mut cache = crate::session::ChainCache::live_synced(&mix, rate as f32);
        let heard = crate::tests_review::render_left(&mix, &mut cache, rate, 0.0, 40 * 512);
        let mut hh = std::collections::hash_map::DefaultHasher::new();
        for v in heard {
            v.to_bits().hash(&mut hh);
        }
        hh.finish()
    };
    let plain = make();
    let h0 = hash(&plain);
    // the same sound as before track groups existed (recorded with 1.1.0's mix code)
    // recorded on Windows: `sin` and `powf` round their last bit differently on other systems
    if cfg!(all(windows, target_arch = "x86_64")) {
        assert_eq!(h0, PLAIN_HASH, "a session without groups renders as before");
    }
    let mut grouped = make();
    let ids: Vec<u64> = grouped.tracks[1..4].iter().map(|t| t.id).collect();
    let g = grouped.group_tracks(&ids).unwrap();
    assert_eq!(hash(&grouped), h0, "a group with neither Mute nor Solo on");
    grouped.set_group_folded(g, true);
    assert_eq!(hash(&grouped), h0, "folded");
    grouped.track_group_mut(g).unwrap().mute = true;
    assert_ne!(hash(&grouped), h0, "the group's Mute is heard");
}

/// The hash of `a_quiet_group_renders_bit_exact`'s plain session, recorded with 1.1.0's code.
const PLAIN_HASH: u64 = 845160994883303999;

/// .sesx has no track groups: the members go out with the group's Mute on them, the window lists
/// "track group not kept", and the conversion carries mute and solo onto the tracks.
#[test]
fn sesx_export_flattens_groups() {
    let mut s = Session::new("X", 48000, 3);
    let ids: Vec<u64> = s.tracks.iter().map(|t| t.id).collect();
    let g = s.group_tracks(&ids[0..2]).unwrap();
    s.track_group_mut(g).unwrap().mute = true;
    let d = temp("sesx");
    let p = d.join("x.sesx");
    crate::sesx::export(&s, &[], &p).expect("written");
    let text = std::fs::read_to_string(&p).unwrap();
    let mutes = text.matches("name=\"mute\" parameterValue=\"1\"").count();
    assert_eq!(mutes, 2, "both members go out muted");
    assert!(crate::compat::issues(&s).iter().any(|i| i.contains("track group not kept")));
    let mut c = s.clone();
    crate::compat::convert(&mut c, 0.1);
    assert!(c.track_groups.is_empty() && c.tracks[0].mute && c.tracks[1].mute && !c.tracks[2].mute);
    let _ = std::fs::remove_dir_all(&d);
}

/// The assistant sees each track's group and sets it by name (a new name makes a group, an
/// existing one takes the track in, an empty one takes it out); the group commands run.
#[test]
fn the_assistant_lists_and_sets_track_groups() {
    let mut h = border_session(&[PLAIN; 4], |_| {});
    // the assistant may edit (Preferences > Control Surface)
    h.app.prefs.mcp_level = 2;
    let ctx = h.ctx.clone();
    let call = |h: &mut Harness, name: &str, args: serde_json::Value| h.app.mcp_call(name, &args, &ctx);
    call(&mut h, "set_track", serde_json::json!({"track": 0, "group": "Drums"})).expect("a new group");
    call(&mut h, "set_track", serde_json::json!({"track": 2, "group": "Drums"})).expect("joins");
    let s = sess(&h);
    assert_eq!(s.track_groups.len(), 1);
    assert_eq!(s.track_groups[0].name, "Drums");
    assert_eq!(s.group_members(s.track_groups[0].id).len(), 2);
    let list = call(&mut h, "list_tracks", serde_json::json!({})).expect("lists");
    let tracks = list["tracks"].as_array().unwrap();
    assert_eq!(tracks[0]["group"]["name"], "Drums");
    assert!(tracks[3]["group"].is_null());
    call(&mut h, "run_command", serde_json::json!({"id": "track.group_fold_all"})).expect("runs");
    assert!(sess(&h).track_groups[0].folded);
    call(&mut h, "set_track", serde_json::json!({"track": 0, "group": ""})).expect("leaves");
    let s = sess(&h);
    assert_eq!(s.group_members(s.track_groups[0].id).len(), 1);
}

/// What else works with groups: a track added or duplicated below a member joins its group,
/// Move Track Up/Down goes within a group / out at its edge / past a whole group, deleting the
/// picked members leaves no empty group, Same Height for All Tracks reaches the folded members,
/// a member's automation lane shows under it (none while folded), an armed member stays armed
/// folded, and a hidden member takes no room (all of them hidden: no header either).
#[test]
fn existing_track_features_keep_working_with_groups() {
    let (mut h, g) = grouped(5, &[1, 2], |s| s.selected_track = 2);
    let ctx = h.ctx.clone();
    h.app.exec("track.add_below", &ctx).expect("adds");
    assert_eq!(sess(&h).group_members(g), 1..4, "added below the last member: joins");
    h.app.session.as_mut().unwrap().selected_track = 1;
    h.app.exec("track.duplicate", &ctx).expect("duplicates");
    assert_eq!(sess(&h).group_members(g), 1..5, "duplicated member: joins");
    // Move Track Up/Down
    let all = ids(&h);
    h.app.session.as_mut().unwrap().selected_track = 1;
    h.app.exec("track.move_up", &ctx).expect("moves");
    assert_eq!(ids(&h), all, "at the group's top edge it leaves, staying in place");
    assert_eq!(sess(&h).tracks[1].group, None);
    assert_eq!(sess(&h).group_members(g), 2..5);
    h.app.session.as_mut().unwrap().selected_track = 0;
    h.app.exec("track.move_down", &ctx).expect("moves");
    assert_eq!(sess(&h).selected_track, 1);
    h.app.exec("track.move_down", &ctx).expect("moves");
    assert_eq!(sess(&h).tracks[4].id, all[0], "an ungrouped track passes the whole group");
    assert_eq!(sess(&h).group_members(g), 1..4);
    ctrl_z(&mut h);
    h.frames(2);
    // delete the picked members: no empty group stays
    {
        let s = h.app.session.as_mut().unwrap();
        let r = s.group_members(g);
        s.picked_tracks = s.tracks[r].iter().map(|t| t.id).collect();
    }
    assert!(h.app.delete_picked_tracks());
    assert!(sess(&h).track_groups.is_empty(), "the group went with its last track");
    ctrl_z(&mut h);
    h.frames(2);
    assert!(sess(&h).track_group(g).is_some(), "undone");
    // Same Height for All Tracks reaches the folded members; the lane; arming
    {
        let s = h.app.session.as_mut().unwrap();
        let r = s.group_members(g);
        s.tracks[r.start].show_vol_env = true;
        s.tracks[r.start].io.input = "In 1".into();
        s.tracks[r.start].arm = true;
        s.tracks[0].height = 111.0;
        s.touch();
    }
    h.frames(3);
    let first = sess(&h).group_members(g).start;
    let lane = h.app.multi_drag.lane_places[first].expect("a member's lane");
    assert!((lane.bottom() - track_row(&h, first).bottom()).abs() < 0.5, "under its own row");
    let ctx2 = h.ctx.clone();
    h.app.session.as_mut().unwrap().selected_track = first;
    h.app.exec("track.group_fold", &ctx2).expect("folds");
    h.frames(2);
    assert!(h.app.multi_drag.lane_places[first].is_none(), "no lane while folded");
    // an armed member still records folded; the take, out of sight, is not selected
    let d = temp("take");
    h.app.prefs.recordings_folder = d.to_string_lossy().into();
    h.app.recording_at = Some((1.0, Some(0)));
    h.app.place_take(crate::audio::AudioData { rate: 48000, ch: vec![vec![0.5; 4800]] });
    let s = sess(&h);
    assert!(s.tracks[first].clips.iter().any(|c| c.start == 1.0), "the take is on the folded track");
    assert!(s.tracks[0].clips.is_empty() && s.selected_clip.is_none(), "nowhere else, and not selected");
    crate::tests_app::double_click_border(&mut h, 0, false);
    assert!(track_heights(&h).iter().all(|t| t.0 == 111.0), "every track, folded ones too: {:?}", track_heights(&h));
    // hidden members
    let s = h.app.session.as_mut().unwrap();
    s.set_group_folded(g, false);
    let r = s.group_members(g);
    for i in r.clone() {
        s.tracks[i].hidden = true;
    }
    let lay = rows(s);
    assert_eq!(lay.rows[lay.group_row[0]].h, 0.0, "every member hidden: no header");
    s.tracks[r.start].hidden = false;
    let lay = rows(s);
    assert_eq!(lay.rows[lay.group_row[0]].h, GROUP_HEAD_H, "one shown: the header comes back");
}

/// The fields of 1.1.0's `Track` (the last version without track groups), for what it reads of a
/// newer file.
#[derive(serde::Serialize, serde::Deserialize)]
struct Track110 {
    id: u64,
    name: String,
    volume_db: f32,
    pan: f32,
    mute: bool,
    solo: bool,
    arm: bool,
    stereo: bool,
    clips: Vec<Clip>,
    rack: Vec<crate::dsp::EffectSlot>,
    #[serde(default)]
    fx: crate::dsp::RackOpts,
    #[serde(default)]
    prerender: bool,
    color: [u8; 3],
    #[serde(default)]
    height: f32,
    #[serde(default)]
    io: crate::session::TrackIo,
    #[serde(default)]
    minimized: bool,
    #[serde(default)]
    send: crate::session::TrackSend,
    #[serde(default)]
    eq_on: bool,
    #[serde(default)]
    eq: Vec<crate::dsp::EqBand>,
    #[serde(default)]
    eq_master: f32,
    #[serde(default)]
    hidden: bool,
    #[serde(default)]
    vol_env: Vec<(f64, f32)>,
    #[serde(default)]
    show_vol_env: bool,
    #[serde(default)]
    auto: crate::session::TrackAuto,
    #[serde(default)]
    bus: bool,
}

// ---- nothing changes on a track off screen (ISSUES #940-#948) --------------------------------

fn exec(h: &mut Harness, id: &str) -> Result<(), String> {
    let ctx = h.ctx.clone();
    h.app.exec(id, &ctx)
}

/// How many clips each track holds.
fn clip_counts(h: &Harness) -> Vec<usize> {
    sess(h).tracks.iter().map(|t| t.clips.len()).collect()
}

/// A clip of 5 s at `at` on track `ti`; its id.
fn put_clip(s: &mut Session, ti: usize, at: f64) -> u64 {
    let id = s.id();
    s.tracks[ti].clips.push(Clip::test(id, 1, at, 5.0));
    id
}

/// A short sound at the session's rate and depth, open as a file (nothing is asked when it is
/// placed).
fn sound(h: &mut Harness) -> u64 {
    let (rate, bits) = (sess(h).rate, sess(h).bits);
    h.app.add_file("snd.wav".into(), None, crate::audio::AudioData { rate, ch: vec![vec![0.1; 4800]; 2] }, bits, bits == 32, "New File")
}

/// Clear All Solos and Mute / Unmute All Tracks count the groups' own mute and solo, as the mix
/// does (ISSUES #940); each is one undo step.
#[test]
fn issue940_all_solos_and_mutes_count_the_groups() {
    let (mut h, g) = grouped(4, &[1, 2], |s| s.track_groups[0].solo = true);
    exec(&mut h, "track.solo_clear").unwrap();
    assert!(sess(&h).track_mute_solo().iter().all(|m| !m.1), "nothing is soloed any more");
    ctrl_z(&mut h);
    h.frames(2);
    assert!(sess(&h).track_group(g).unwrap().solo, "undone");
    {
        let s = h.app.session.as_mut().unwrap();
        s.track_groups[0].solo = false;
        s.track_groups[0].mute = true;
        s.tracks[0].mute = true;
        s.tracks[3].mute = true;
    }
    h.app.session_push("Test Mutes");
    exec(&mut h, "track.mute_all").unwrap();
    assert!(sess(&h).track_mute_solo().iter().all(|m| !m.0), "every track is muted: all are unmuted, the group's too");
    assert_eq!(hist_labels(&h).last().map(String::as_str), Some("Unmute All Tracks"));
    exec(&mut h, "track.mute_all").unwrap();
    assert!(sess(&h).track_mute_solo().iter().all(|m| m.0), "and muted again");
}

/// A file dropped on a group's header, from outside or from the Files panel, lands on the
/// group's first track on screen; on a folded group's header it lands nowhere (never on a new
/// track at the bottom), and says why; below the last track it makes a new one (ISSUES #941).
#[test]
fn issue941_a_file_dropped_on_a_group_header_stays_with_the_group() {
    let d = temp("drop941");
    let wav = d.join("a.wav");
    let (mut h, g) = grouped(5, &[0, 1, 2], |s| s.tracks[0].hidden = true);
    let fid = sound(&mut h);
    let (rate, bits) = (sess(&h).rate, sess(&h).bits);
    crate::audio::save_wav(&wav, &crate::audio::AudioData { rate, ch: vec![vec![0.1; 4800]; 2] }, bits, bits == 32).unwrap();
    let outside = |h: &mut Harness, p: Pos2| {
        h.app.files_drop_rects.clear();
        h.frames_with_drop(p, vec![wav.clone()]);
        crate::tests_app::frames_until(h, 0, |h| h.app.pending_placements.is_empty());
    };
    let from_panel = |h: &mut Harness, p: Pos2| {
        h.frames_with(1, vec![egui::Event::PointerMoved(p), primary(p, true)]);
        egui::DragAndDrop::set_payload(&h.ctx, fid);
        h.frames_with(2, vec![egui::Event::PointerMoved(p + vec2(3.0, 0.0))]);
        h.frames_with(1, vec![primary(p, false)]);
        h.frames(2);
    };
    let spot = |h: &Harness| pos2(geo(h).1.left() + 300.0, group_row(h, 0).center().y);
    let p = spot(&h);
    outside(&mut h, p);
    assert_eq!(clip_counts(&h), [0, 1, 0, 0, 0], "from outside: the first track shown");
    from_panel(&mut h, p);
    assert_eq!(clip_counts(&h), [0, 2, 0, 0, 0], "from the Files panel: the same");
    h.app.session.as_mut().unwrap().set_group_folded(g, true);
    h.frames(2);
    let p = spot(&h);
    for (what, drop) in [("outside", &outside as &dyn Fn(&mut Harness, Pos2)), ("the Files panel", &from_panel)] {
        h.app.status.clear();
        drop(&mut h, p);
        assert_eq!(clip_counts(&h), [0, 2, 0, 0, 0], "from {what}: nothing lands on a folded group");
        assert_eq!(h.app.status, crate::ui_multi::FOLDED_DROP, "from {what}: said");
    }
    let below = pos2(p.x, track_row(&h, 4).bottom() + 20.0);
    outside(&mut h, below);
    assert_eq!(clip_counts(&h), [0, 2, 0, 0, 0, 1], "below the last track: a new one");
    let below = pos2(p.x, track_row(&h, 5).bottom() + 20.0);
    from_panel(&mut h, below);
    assert_eq!(clip_counts(&h), [0, 2, 0, 0, 0, 1, 1]);
    let _ = std::fs::remove_dir_all(&d);
}

/// Picked clips dragged up or down count the tracks on screen: none lands on a folded or hidden
/// track, and a clip of the unit on a track off screen keeps its track (ISSUES #942).
#[test]
fn issue942_a_dragged_unit_skips_the_tracks_off_screen() {
    let mut unit = (0, 0, 0);
    let (mut h, _) = grouped(7, &[1, 2], |s| {
        s.tracks[4].hidden = true;
        unit = (put_clip(s, 0, 1.0), put_clip(s, 3, 1.0), put_clip(s, 1, 1.0));
        let g = s.track_groups[0].id;
        s.set_group_folded(g, true);
        s.selected_clips = vec![unit.0, unit.1, unit.2];
        s.selected_clip = Some(unit.1);
    });
    h.app.snapping = false;
    h.app.tool = crate::app::Tool::Move;
    h.frames(2);
    let (_, lanes, _) = geo(&h);
    let view = sess(&h).view;
    let x = lanes.left() + (((3.0 - view.0) / (view.1 - view.0)) as f32) * lanes.width();
    // on the clip's name bar
    let at = |h: &Harness, ti: usize| pos2(x, track_row(h, ti).top() + 9.0);
    let (from, to) = (at(&h, 3), at(&h, 5));
    drag_path(&mut h, &[from, to]);
    let place = |h: &Harness, id: u64| sess(h).find_clip(id).unwrap().0;
    assert_eq!(place(&h, unit.1), 5, "the clip in hand is under the pointer (track 4 is hidden)");
    assert_eq!(place(&h, unit.0), 3, "one track on screen down, past the folded group");
    assert_eq!(place(&h, unit.2), 1, "the one off screen keeps its track");
    // and back up
    drag_path(&mut h, &[to, from]);
    assert_eq!((place(&h, unit.1), place(&h, unit.0), place(&h, unit.2)), (3, 0, 1));
}

/// With a folded group's header clicked, or a hidden track current, Paste and the track
/// commands change nothing and say why, and the Insert commands use the next track on screen
/// (ISSUES #943).
#[test]
fn issue943_nothing_lands_on_a_track_off_screen() {
    for folded in [true, false] {
        let (mut h, _) = grouped(4, &[1, 2], |s| {
            put_clip(s, 1, 50.0);
            if folded {
                let g = s.track_groups[0].id;
                s.set_group_folded(g, true);
            } else {
                s.tracks[1].hidden = true;
                s.tracks[2].hidden = true;
                s.selected_track = 1;
            }
        });
        if folded {
            let head = group_row(&h, 0);
            h.click(pos2(head.left() + 120.0, head.bottom() - 3.0));
            h.frames(2);
        }
        assert_eq!(sess(&h).selected_track, 1);
        let fid = sound(&mut h);
        let mut c = Clip::test(1, fid, 0.0, 0.1);
        c.file_id = fid;
        h.app.clip_clipboard = Some(c);
        h.app.mode = crate::app::Mode::Multitrack;
        let steps = hist_labels(&h).len();
        let before = sess(&h).tracks.clone();
        h.app.paste(false);
        assert!(h.app.status.starts_with("Not pasted"), "{}", h.app.status);
        for id in [
            "track.duplicate",
            "track.add_below",
            "track.group",
            "track.delete",
            "track.move_down",
            "track.automation_point",
            "track.automation_clear",
            "view.volume_automation",
            "clip.match_loudness",
            "edit.select_track_clips",
        ] {
            assert!(exec(&mut h, id).is_err(), "{id} is refused (folded: {folded})");
        }
        assert_eq!(sess(&h).tracks, before, "nothing changed (folded: {folded})");
        assert_eq!(hist_labels(&h).len(), steps, "and no undo step");
        h.app.insert_into_multitrack(fid);
        assert_eq!(clip_counts(&h), [0, 1, 0, 1], "Insert into Multitrack: the next track on screen");
        h.app.session.as_mut().unwrap().selected_track = 1;
        h.app.insert_into_session_now(fid, false);
        assert_eq!(clip_counts(&h), [0, 1, 0, 2], "Insert into Existing Session too");
    }
}

/// A click on an open group's header picks its tracks on screen only, so Delete leaves a hidden
/// one alone; tracks hidden after they were picked are let go too (ISSUES #944).
#[test]
fn issue944_a_group_header_never_picks_hidden_tracks() {
    let (mut h, g) = grouped(5, &[1, 2, 3], |s| s.tracks[1].hidden = true);
    let all = ids(&h);
    let head = group_row(&h, 0);
    h.click(pos2(head.left() + 120.0, head.bottom() - 3.0));
    h.frames(2);
    assert_eq!(sess(&h).picked_tracks, all[2..4]);
    assert_eq!(sess(&h).selected_track, 2, "the first one on screen is the current one");
    press_keys(&mut h, egui::Key::Delete, Default::default());
    h.frames(2);
    assert_eq!(ids(&h), [all[0], all[1], all[4]], "the hidden track stays");
    assert_eq!(sess(&h).group_members(g), 1..2);
    // picked, then hidden
    h.app.session.as_mut().unwrap().picked_tracks = vec![all[4]];
    exec(&mut h, "tracks.hide_all").unwrap();
    assert!(sess(&h).picked_tracks.is_empty(), "a hidden track is let go");
}

/// Fit all tracks (a double-click on the vertical navigator) scales the open tracks on screen
/// and leaves the others' heights alone; with none on screen it changes nothing (ISSUES #945).
#[test]
fn issue945_fit_leaves_the_tracks_off_screen_alone() {
    let (mut h, g) = grouped(5, &[1, 2], |s| {
        s.tracks[3].hidden = true;
        let g = s.track_groups[0].id;
        s.set_group_folded(g, true);
    });
    let (_, lanes, _) = geo(&h);
    let nav = pos2(lanes.right() + 8.0, lanes.center().y);
    crate::tests_app::double_click_at(&mut h, nav);
    let hs: Vec<f32> = track_heights(&h).iter().map(|t| t.0).collect();
    assert!(hs[0] > 100.0 && hs[4] > 100.0, "the tracks on screen fill the view: {hs:?}");
    assert_eq!(hs[1..4], [64.0; 3], "the others keep their height");
    {
        let s = h.app.session.as_mut().unwrap();
        s.set_group_folded(g, true);
        s.tracks[0].hidden = true;
        s.tracks[4].hidden = true;
    }
    h.frames(2);
    crate::tests_app::double_click_at(&mut h, nav);
    assert_eq!(track_heights(&h).iter().map(|t| t.0).collect::<Vec<_>>(), hs, "nothing on screen: nothing changes");
}

/// Keyframes picked on a track are let go when it goes off screen, folded by the arrow or a
/// command or hidden, so Delete does not remove them unseen (ISSUES #946).
#[test]
fn issue946_delete_leaves_keyframes_off_screen_alone() {
    type Hide = fn(&mut Harness);
    let ways: [(&str, Hide); 4] = [
        ("the arrow", |h| {
            let a = fold_arrow(h, 0);
            h.click(a);
        }),
        ("Fold Group", |h| exec(h, "track.group_fold").unwrap()),
        ("Fold All Groups", |h| exec(h, "track.group_fold_all").unwrap()),
        ("Hide All Tracks", |h| exec(h, "tracks.hide_all").unwrap()),
    ];
    for (what, hide) in ways {
        for on_clip in [false, true] {
            let mut clip = 0;
            let (mut h, _) = grouped(3, &[1, 2], |s| {
                clip = put_clip(s, 1, 0.0);
                s.tracks[1].clips[0].env = vec![(0.0, 0.0), (1.0, -6.0)];
                s.tracks[1].vol_env = vec![(0.0, 0.0), (1.0, -6.0)];
                s.tracks[1].show_vol_env = true;
                s.selected_track = 1;
            });
            let t = if on_clip { crate::keys::EnvTarget::ClipVol(clip) } else { crate::keys::EnvTarget::TrackVol(sess(&h).tracks[1].id) };
            h.app.multi_drag.key_sel.target = Some(t);
            h.app.multi_drag.key_sel.idx = vec![0, 1];
            h.frames(2);
            assert_eq!(h.app.multi_drag.key_sel.idx.len(), 2, "picked");
            let before = sess(&h).tracks[1].clone();
            hide(&mut h);
            press_keys(&mut h, egui::Key::Delete, Default::default());
            h.frames(2);
            assert_eq!(sess(&h).tracks[1].vol_env, before.vol_env, "{what}: the lane stays");
            assert_eq!(sess(&h).tracks[1].clips, before.clips, "{what}: the clip stays");
        }
    }
}

/// Several files dropped on a track (inserted at once: `issue959_…`) go to the tracks on screen from there
/// down, then to new ones; never to a folded or hidden one (ISSUES #948).
#[test]
fn issue948_several_files_skip_the_tracks_off_screen() {
    let d = temp("drop948");
    let (mut h, _) = grouped(5, &[1, 2], |s| {
        s.tracks[3].hidden = true;
        let g = s.track_groups[0].id;
        s.set_group_folded(g, true);
    });
    let rate = sess(&h).rate;
    let paths = wav_files(&h, &d, 4, &|_| rate);
    h.app.files_drop_rects.clear();
    let p = pos2(geo(&h).1.left() + 300.0, track_row(&h, 0).center().y);
    h.frames_with_drop(p, paths);
    crate::tests_app::frames_until(&mut h, 0, |h| h.app.pending_placements.is_empty());
    assert_eq!(clip_counts(&h), [1, 0, 0, 0, 1, 1, 1], "{}", h.app.status);
    let _ = std::fs::remove_dir_all(&d);
}

/// `n` WAV files of half a second in `d` at the session's settings (`rate`: another one for file k).
fn wav_files(h: &Harness, d: &std::path::Path, n: usize, rate: &dyn Fn(usize) -> u32) -> Vec<std::path::PathBuf> {
    let bits = sess(h).bits;
    let make = |i: usize| {
        let p = d.join(format!("{i}.wav"));
        crate::audio::save_wav(&p, &crate::audio::AudioData { rate: rate(i), ch: vec![vec![0.1; 24_000]; 2] }, bits, bits == 32).unwrap();
        p
    };
    (0..n).map(make).collect()
}

/// Multitrack > Insert Files with `paths` picked in its dialog.
fn insert_files(h: &mut Harness, paths: Vec<std::path::PathBuf>) {
    crate::sysui::PICKED.set(Some(paths));
    let ctx = h.ctx.clone();
    h.app.exec("multitrack.insert_files", &ctx).expect("ran");
}

/// The names of the clips on each track.
fn clip_names(h: &Harness) -> Vec<Vec<String>> {
    sess(h).tracks.iter().map(|t| t.clips.iter().map(|c| c.name.clone()).collect()).collect()
}

/// ISSUES #957, #961: files put on new tracks (Insert Files, or dropped below the last track) are on
/// them in the order given, whichever is read first, and none waits for another: the tracks are
/// there at once, also those of one still being read and one with a Sample Rate Mismatch question.
#[test]
fn issue957_new_tracks_are_in_the_order_of_the_files() {
    use crate::app::Dialog;
    for dropped in [false, true] {
        let d = temp(if dropped { "order957d" } else { "order957" });
        let (mut h, _) = grouped(2, &[0], |s| s.track_groups[0].folded = false);
        let rate = sess(&h).rate;
        let paths = wav_files(&h, &d, 5, &|i| if i == 3 { rate / 2 } else { rate });
        let open = |h: &mut Harness, p: &std::path::PathBuf| {
            h.app.open_path(p);
            crate::tests_app::frames_until(h, 0, |h| h.app.imports.is_empty());
            h.app.file_at(p).expect("open")
        };
        // the first one takes long to read, the third is open already
        let first = open(&mut h, &paths[0]);
        open(&mut h, &paths[2]);
        let (go, gate) = std::sync::mpsc::channel();
        h.app.imports.start_after(first, paths[0].clone(), gate);
        h.app.mode = crate::app::Mode::Multitrack;
        h.frames(2);
        let before = clip_names(&h);
        if dropped {
            h.app.files_drop_rects.clear();
            let below = pos2(geo(&h).1.left() + 300.0, track_row(&h, 1).bottom() + 30.0);
            h.frames_with_drop(below, paths.clone());
        } else {
            let s = h.app.session.as_mut().unwrap();
            s.selected_track = 1;
            s.tracks[1].hidden = true;
            insert_files(&mut h, paths.clone());
        }
        let second = h.app.file_at(&paths[4]).expect("being read");
        crate::tests_app::frames_until(&mut h, 0, |h| !h.app.imports.is_pending(second));
        h.frames(3);
        assert_eq!(clip_names(&h)[2..], [&[][..], &["1"], &["2"], &[], &["4"]], "dropped {dropped}: the ready ones are in at once");
        assert!(matches!(h.app.dialog, Some(Dialog::RateMismatch { .. })), "one asks its question");
        go.send(()).unwrap();
        crate::tests_app::frames_until(&mut h, 0, |h| !clip_names(h)[2].is_empty());
        assert_eq!(clip_names(&h)[2..], [&["0"][..], &["1"], &["2"], &[], &["4"]], "dropped {dropped}: the slow one is on its own");
        let keep = crate::tests_app::find_all_named(&mut h, "Keep it as it is (plays faster / slower)").into_iter().next().expect("the button");
        h.click(keep.center());
        crate::tests_app::frames_until(&mut h, 0, |h| h.app.pending_placements.is_empty());
        assert_eq!(clip_names(&h)[..2], before[..], "dropped {dropped}");
        assert_eq!(clip_names(&h)[2..], [["0"], ["1"], ["2"], ["3"], ["4"]], "dropped {dropped}: in the order given");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// ISSUES #957, #978: a file that can't be read leaves its track empty, and the ones after it go on.
#[test]
fn issue957_an_unreadable_file_holds_nothing_back() {
    let d = temp("broken957");
    let (mut h, _) = grouped(1, &[0], |s| s.tracks[0].hidden = true);
    let rate = sess(&h).rate;
    let paths = wav_files(&h, &d, 3, &|_| rate);
    std::fs::write(&paths[0], b"not a wave file at all").unwrap();
    insert_files(&mut h, paths);
    crate::tests_app::frames_until(&mut h, 0, |h| h.app.pending_placements.is_empty());
    assert_eq!(clip_names(&h)[1..], [&[][..], &["1"], &["2"]], "{}", h.app.status);
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #959: Insert Files with a folded or hidden current track puts its files on the tracks on
/// screen from there down, then on new ones.
#[test]
fn issue959_insert_files_skips_the_tracks_off_screen() {
    for (current, want) in [(1, vec![0, 0, 0, 0, 1, 1, 1]), (3, vec![0, 0, 0, 0, 1, 1, 1]), (0, vec![1, 0, 0, 0, 1, 1])] {
        let d = temp(&format!("insert959-{current}"));
        let (mut h, _) = grouped(5, &[1, 2], |s| {
            s.tracks[3].hidden = true;
            let g = s.track_groups[0].id;
            s.set_group_folded(g, true);
            s.selected_track = current;
        });
        assert_eq!(sess(&h).selected_track, current, "(the current track)");
        let rate = sess(&h).rate;
        let paths = wav_files(&h, &d, 3, &|_| rate);
        insert_files(&mut h, paths);
        crate::tests_app::frames_until(&mut h, 0, |h| h.app.pending_placements.is_empty());
        assert_eq!(clip_counts(&h), want, "from track {current}: {}", h.app.status);
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// File `p` opened, then read again until the sender returned says go: a file slow to read.
fn slow_file(h: &mut Harness, p: &std::path::Path) -> (u64, std::sync::mpsc::Sender<()>) {
    h.app.open_path(p);
    crate::tests_app::frames_until(h, 0, |h| h.app.imports.is_empty());
    let id = h.app.file_at(p).expect("open");
    let (go, gate) = std::sync::mpsc::channel();
    h.app.imports.start_after(id, p.to_path_buf(), gate);
    h.app.mode = crate::app::Mode::Multitrack;
    (id, go)
}

/// Frames until nothing is read or waits any more.
fn all_in(h: &mut Harness) {
    assert!(crate::tests_app::frames_until(h, 0, |h| h.app.imports.is_empty() && h.app.pending_placements.is_empty()), "{:?}", h.app.pending_placements);
}

/// ISSUES #960: a file AudioCraft holds as an Offline placeholder goes into the session when it is
/// back, whichever way it is put there; one still missing says so and nothing waits; one relinked to
/// an open file meanwhile goes in as that file.
#[test]
fn issue960_an_offline_file_put_into_the_session() {
    use crate::app::Dialog;
    let d = temp("offline960");
    for way in ["Insert Files", "dropped", "with a session"] {
        for back in [true, false] {
            let (mut h, _) = grouped(2, &[0], |s| s.selected_track = 1);
            let rate = sess(&h).rate;
            let p = wav_files(&h, &d, 1, &|_| rate).remove(0);
            let id = h.app.add_offline(p.clone(), rate);
            if !back {
                std::fs::remove_file(&p).unwrap();
            }
            match way {
                "Insert Files" => insert_files(&mut h, vec![p.clone()]),
                "dropped" => {
                    h.app.files_drop_rects.clear();
                    let on = pos2(geo(&h).1.left() + 300.0, track_row(&h, 1).center().y);
                    h.frames_with_drop(on, vec![p.clone()]);
                }
                _ => h.app.add_into_session(vec![p.clone()]),
            }
            all_in(&mut h);
            let clips: Vec<&Clip> = sess(&h).tracks.iter().flat_map(|t| &t.clips).collect();
            if back {
                assert_eq!(clips.iter().map(|c| c.file_id).collect::<Vec<_>>(), [id], "{way}: {}", h.app.status);
                assert!((clips[0].len - 0.5).abs() < 1e-6 && !h.app.offline.contains_key(&id), "{way}: all of it, read");
            } else {
                assert!(clips.is_empty() && h.app.offline.contains_key(&id), "{way}: nothing goes in");
                assert!(matches!(&h.app.dialog, Some(Dialog::Message(t, _)) if t == "Could not open file"), "{way}: it says why");
                assert!(h.app.status.contains("offline: not inserted"), "{way}: {}", h.app.status);
            }
        }
    }
    // from the Files panel: nothing is read there (Relink Media does it), and it says so
    let (mut h, _) = grouped(1, &[0], |_| ());
    let id = h.app.add_offline(d.join("gone.wav"), sess(&h).rate);
    for k in 0..3 {
        h.app.status.clear();
        match k {
            0 => h.app.place_file(id, 0, 0.0),
            1 => h.app.insert_into_multitrack(id),
            _ => h.app.insert_into_session_now(id, false),
        }
        assert_eq!(clip_counts(&h), [0], "way {k}");
        assert!(h.app.status.contains("offline: not inserted") && h.app.pending_placements.is_empty(), "way {k}: {}", h.app.status);
    }
    // nor does an assistant put its silence in
    h.app.prefs.mcp_level = 2;
    let ctx = h.ctx.clone();
    let said = h.app.mcp_call("add_clip", &serde_json::json!({"file": "gone.wav", "track": 0, "start": 0.0}), &ctx).unwrap_err();
    assert!(said.contains("offline"), "{said}");
    // relinked to a file that is open, while it was read
    let rate = sess(&h).rate;
    let paths = wav_files(&h, &d, 2, &|_| rate);
    let (other, _) = slow_file(&mut h, &paths[1]);
    let id = h.app.add_offline(paths[0].clone(), rate);
    let (_go, gate) = std::sync::mpsc::channel();
    h.app.imports.start_after(id, paths[0].clone(), gate);
    h.app.place_file(id, 0, 0.0);
    h.app.relink_file(id, &paths[1], false).expect("relinked");
    crate::tests_app::frames_until(&mut h, 0, |h| h.app.pending_placements.is_empty());
    assert_eq!(sess(&h).tracks[0].clips.iter().map(|c| c.file_id).collect::<Vec<_>>(), [other]);
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #961: a file that waits (still being read, or for its question) keeps its place in its own
/// session: another one shown meanwhile does not get it, it goes in when its session comes back, and
/// Close Unused Media leaves it open.
#[test]
fn issue961_waiting_files_stay_with_their_session() {
    use crate::app::Dialog;
    use crate::filecmds::CloseAfter;
    let d = temp("wait961");
    let (mut h, _) = grouped(1, &[0], |s| s.tracks[0].hidden = true);
    let rate = sess(&h).rate;
    let paths = wav_files(&h, &d, 4, &|i| if i == 3 { rate / 2 } else { rate });
    let (slow, go) = slow_file(&mut h, &paths[0]);
    h.app.open_relink("");
    insert_files(&mut h, paths.clone());
    crate::tests_app::frames_until(&mut h, 0, |h| h.app.pending_placements.len() == 2 && !h.app.file(h.app.pending_placements[1].file).unwrap().importing);
    assert_eq!(clip_names(&h)[1..], [&[][..], &["1"], &["2"], &[]], "the ready ones are in at once");
    let asks = h.app.pending_placements[1].file;
    let open = |h: &Harness| h.app.file(slow).is_some() && h.app.file(asks).is_some();
    h.app.finish_close_after(CloseAfter::Unused);
    assert!(open(&h), "the two that wait stay open");
    // another session meanwhile; its own Close Unused Media leaves them too
    let uid = sess(&h).uid;
    h.app.insert_into_session_now(h.app.files[0].id, true);
    assert_ne!(sess(&h).uid, uid);
    let there = clip_counts(&h);
    go.send(()).unwrap();
    crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
    h.frames(3);
    h.app.finish_close_after(CloseAfter::Unused);
    assert!(open(&h), "they are the other session's");
    assert_eq!(clip_counts(&h), there, "nothing of them lands here");
    assert!(h.app.dialog.is_none(), "nor is anything asked");
    assert!(h.app.switch_session(uid));
    crate::tests_app::frames_until(&mut h, 0, |h| h.app.dialog.is_some());
    assert_eq!(clip_names(&h)[1..], [&["0"][..], &["1"], &["2"], &[]], "back: the slow one is in its place");
    // the question shown goes with its session, and is asked again when that is back
    assert!(matches!(&h.app.dialog, Some(Dialog::RateMismatch { waiting, .. }) if waiting.file == asks));
    let second = h.app.extra.parked[0].session.uid;
    assert!(h.app.switch_session(second));
    h.frames(3);
    assert!(h.app.dialog.is_none());
    assert!(h.app.switch_session(uid));
    h.frames(3);
    assert!(matches!(&h.app.dialog, Some(Dialog::RateMismatch { waiting, .. }) if waiting.file == asks));
    // cancelled: that file is left out, its track stays, and it is not asked about again
    h.app.cancel_dialog();
    h.frames(3);
    assert!(h.app.dialog.is_none() && h.app.pending_placements.is_empty());
    assert_eq!(clip_names(&h)[1..], [&["0"][..], &["1"], &["2"], &[]]);
    assert_eq!(h.app.status, "3.wav was not inserted, its track stays");
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #961, #969, #970: a file still being read goes on the track made for it, wherever that is by
/// then, also while the person drags; nothing else moves. Where the track was deleted, or the
/// insert undone, the file comes back with it, or goes nowhere once no undo step has it.
#[test]
fn issue961_a_late_file_goes_on_its_own_track() {
    let d = temp("late961");
    for case in ["moved", "dragging", "deleted", "deleted, then undone", "undone", "undone, then redone", "undone, then another edit"] {
        let (mut h, g) = grouped(2, &[0], |s| s.tracks[1].hidden = true);
        let rate = sess(&h).rate;
        let paths = wav_files(&h, &d, 3, &|_| rate);
        let (slow, go) = slow_file(&mut h, &paths[0]);
        h.app.session.as_mut().unwrap().selected_track = 1;
        h.app.session_push("Before");
        let n = if case.starts_with("undone") { 1 } else { 3 };
        insert_files(&mut h, paths[..n].to_vec());
        crate::tests_app::frames_until(&mut h, 0, |h| h.app.pending_placements.len() == 1);
        assert_eq!(clip_names(&h)[2..], [vec![], vec!["1".to_string()], vec!["2".to_string()]][..n], "{case}: a track for each at once");
        assert_eq!(h.app.session_hist.iter().filter(|(l, _)| l == "Insert Files").count(), 1, "{case}: the new tracks are one step");
        let own = sess(&h).tracks[2].id;
        let s = h.app.session.as_mut().unwrap();
        match case {
            "moved" => {
                assert!(s.move_track_to(2, 0, Some(g)));
                h.app.session_push("Move Track");
            }
            "deleted" | "deleted, then undone" => {
                s.delete_track(2);
                h.app.session_push("Delete Track");
            }
            "dragging" => h.app.multi_drag.drag = crate::ui_multi::MDrag::LaneH { start_h: 80.0, start_y: 0.0 },
            _ => h.app.undo(),
        }
        if case == "undone, then another edit" {
            h.app.session.as_mut().unwrap().tracks[0].volume_db = -3.0;
            h.app.session_push("Track Volume");
        }
        let before = (ids(&h), hist_labels(&h));
        assert_eq!(before.0.contains(&own), matches!(case, "moved" | "dragging"), "({case})");
        go.send(()).unwrap();
        while h.app.imports.is_pending(slow) {
            h.app.tick_imports(&h.ctx.clone());
        }
        let on = |h: &Harness| sess(h).tracks.iter().filter(|t| t.clips.iter().any(|c| c.file_id == slow)).map(|t| t.id).collect::<Vec<_>>();
        match case {
            "moved" | "dragging" => assert_eq!((on(&h), ids(&h)), (vec![own], before.0), "{case}: at once, and every track stays in its place"),
            "undone, then another edit" => assert!(on(&h).is_empty() && h.app.pending_placements.is_empty(), "{case}: nothing can bring it back"),
            _ => {
                h.frames(3);
                assert_eq!((on(&h), ids(&h), hist_labels(&h)), (vec![], before.0, before.1), "{case}: nothing lands without its track");
                match case {
                    "deleted, then undone" => h.app.undo(),
                    "undone, then redone" => h.app.redo(),
                    _ => continue,
                }
                all_in(&mut h);
                assert_eq!(on(&h), [own], "{case}: it comes back with its track");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Answer the Sample Rate Mismatch question on screen (0: Cancel).
fn answer(h: &mut Harness, choice: u8) {
    if choice == 0 {
        return h.app.cancel_dialog();
    }
    let Some(Dialog::RateMismatch { waiting, .. }) = h.app.dialog.take() else { panic!("no question: {:?}, {}", h.app.pending_placements, h.app.status) };
    h.app.dialog_commit(&Dialog::RateMismatch { waiting, choice });
}

/// Frames until the Sample Rate Mismatch question is up.
fn asked(h: &mut Harness) {
    assert!(crate::tests_app::frames_until(h, 0, |h| matches!(h.app.dialog, Some(Dialog::RateMismatch { .. }))), "{:?}", h.app.pending_placements);
}

/// A WAV file of half a second in `d`, in the format of `h`'s session, with `channels` of sound.
fn wav_of(h: &Harness, d: &std::path::Path, name: &str, channels: usize) -> std::path::PathBuf {
    let (rate, bits) = (sess(h).rate, sess(h).bits);
    let p = d.join(name);
    crate::audio::save_wav(&p, &crate::audio::AudioData { rate, ch: vec![vec![0.1; 24_000]; channels] }, bits, bits == 32).unwrap();
    p
}

/// ISSUES #978, #979, #980, #981: AudioCraft never removes a track by itself. A file that can't be
/// read, was closed, or whose question was closed leaves its new track, and nothing else changes:
/// no undo step, Redo still there, every track at its number, the rack window open; it is said.
#[test]
fn issue978_the_track_of_a_file_left_out_stays() {
    let d = temp("left978");
    for case in ["unreadable", "closed", "question closed", "offline"] {
        let (mut h, _) = grouped(1, &[0], |s| s.tracks[0].hidden = true);
        let rate = sess(&h).rate;
        let paths = wav_files(&h, &d, 1, &|_| if case == "question closed" { rate / 2 } else { rate });
        let (id, go) = if case == "offline" {
            let id = h.app.add_offline(paths[0].clone(), rate);
            let (go, gate) = std::sync::mpsc::channel();
            h.app.imports.start_after(id, paths[0].clone(), gate);
            (id, go)
        } else {
            slow_file(&mut h, &paths[0])
        };
        h.app.place_file(id, crate::app::NEW_TRACK, 0.0);
        // a track after it, with an effect whose window is open; and an edit to redo
        let s = h.app.session.as_mut().unwrap();
        s.add_track(true);
        s.tracks[2].rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::FftFilter { points: vec![(100.0, 0.0)] })];
        h.app.session_push("Add Track");
        h.app.rack_window = Some((crate::rack::RackTarget::Track(2), 0));
        h.app.session.as_mut().unwrap().tracks[0].volume_db = -3.0;
        h.app.session_push("Track Volume");
        h.app.undo();
        h.app.rack_window = Some((crate::rack::RackTarget::Track(2), 0));
        let before = (ids(&h), hist_labels(&h));
        match case {
            "unreadable" => std::fs::write(&paths[0], b"not a wave file at all").unwrap(),
            "offline" => std::fs::remove_file(&paths[0]).unwrap(),
            "closed" => h.app.files.retain(|f| f.id != id),
            _ => {}
        }
        let _ = go.send(());
        if case == "question closed" {
            asked(&mut h);
            h.app.cancel_dialog();
        }
        all_in(&mut h);
        h.frames(2);
        assert_eq!((ids(&h), hist_labels(&h)), before, "{case}: every track where it was, no step");
        let want = if case == "offline" { "0.wav is offline: not inserted, its track stays" } else { "0.wav was not inserted, its track stays" };
        assert_eq!(h.app.status, want, "{case}");
        assert!(h.app.rack_window.is_some(), "{case}: the rack window stays open");
        h.app.redo();
        assert_eq!((sess(&h).tracks[0].volume_db, clip_counts(&h)), (-3.0, vec![0; 3]), "{case}: Redo is still there");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #961, #975, #977: a track made for a file that was not read yet is mono or stereo as the
/// file is, whatever was done to the track meanwhile, unless the person made it mono; and a file
/// that lands there in the place of one that failed is heard in stereo.
#[test]
fn issue975_a_new_track_is_as_wide_as_its_file() {
    let d = temp("wide975");
    for (channels, meanwhile, stereo) in [(1, "", false), (2, "", true), (1, "volume", false), (2, "volume", true), (2, "mono", false), (2, "failed", true)] {
        let (mut h, _) = grouped(1, &[0], |s| s.tracks[0].hidden = true);
        let p = wav_of(&h, &d, "a.wav", channels);
        if meanwhile == "failed" {
            let broken = d.join("broken.wav");
            std::fs::write(&broken, b"not a wave file at all").unwrap();
            insert_files(&mut h, vec![broken]);
        } else {
            insert_files(&mut h, vec![p.clone()]);
        }
        assert!(h.app.imports.is_pending(h.app.pending_placements[0].file), "(not read yet)");
        let t = &mut h.app.session.as_mut().unwrap().tracks[1];
        match meanwhile {
            "volume" => (t.volume_db, t.name) = (-3.0, "Mine".into()),
            "mono" => t.stereo = false,
            "failed" => {
                h.app.open_path(&p);
                let second = h.app.file_at(&p).unwrap();
                h.app.place_file(second, 1, 0.0);
            }
            _ => {}
        }
        h.app.session.as_mut().unwrap().touch();
        all_in(&mut h);
        assert_eq!((sess(&h).tracks[1].stereo, clip_counts(&h)), (stereo, vec![0, 1]), "{channels} channels, {meanwhile}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #976: with its track gone while the Sample Rate Mismatch question is up, no answer changes
/// the file, the session or another clip; the question closes, and comes again with the track.
#[test]
fn issue976_an_answer_for_a_track_that_is_gone_changes_nothing() {
    let d = temp("gone976");
    let (mut h, _) = grouped(1, &[0], |_| ());
    let rate = sess(&h).rate;
    let p = wav_files(&h, &d, 1, &|_| rate / 2).remove(0);
    let other = put_clip(h.app.session.as_mut().unwrap(), 0, 0.0);
    h.app.session.as_mut().unwrap().selected_clip = Some(other);
    h.app.session_push("A Clip");
    insert_files(&mut h, vec![p.clone()]);
    h.app.session.as_mut().unwrap().selected_track = 0;
    let file = h.app.file_at(&p).unwrap();
    for choice in 1..=3 {
        h.app.session.as_mut().unwrap().selected_track = 0;
        let at = sess(&h).tracks.len();
        if choice == 1 {
            h.app.pending_placements.clear();
        }
        h.app.place_file(file, crate::app::NEW_TRACK, 0.0);
        asked(&mut h);
        h.app.session.as_mut().unwrap().delete_track(at);
        h.app.session_push("Delete Track");
        let state = |h: &Harness| (sess(h).hist_state(), hist_labels(h), h.app.file(file).unwrap().format(), h.app.file(file).unwrap().history.len());
        let before = state(&h);
        // answered in the very frame it went
        answer(&mut h, choice);
        assert!(state(&h) == before, "answer {choice}: nothing is changed for a file that goes nowhere");
        h.frames(2);
        assert!(h.app.dialog.is_none() && state(&h) == before, "answer {choice}");
        h.app.undo();
        asked(&mut h);
        // or not answered: the question goes with the track
        h.app.redo();
        h.frames(2);
        assert!(h.app.dialog.is_none(), "answer {choice}: the question goes with the track");
        h.app.undo();
        asked(&mut h);
        answer(&mut h, 0);
        all_in(&mut h);
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #982, #1054: files go on new tracks as one undo step, tracks and clips, one that is read later too.
#[test]
fn issue982_files_inserted_at_once_are_one_step() {
    let d = temp("step982");
    let (mut h, _) = grouped(1, &[0], |s| s.tracks[0].hidden = true);
    let rate = sess(&h).rate;
    let paths = wav_files(&h, &d, 4, &|_| rate);
    for p in &paths[1..] {
        h.app.open_path(p);
    }
    crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
    h.app.mode = crate::app::Mode::Multitrack;
    let before = (ids(&h), hist_labels(&h));
    insert_files(&mut h, paths[1..].to_vec());
    assert_eq!(clip_counts(&h), [0, 1, 1, 1]);
    assert_eq!(hist_labels(&h)[before.1.len()..], ["Insert Files"], "one step for all of it");
    h.app.undo();
    assert_eq!(ids(&h), before.0, "and one Undo");
    let (_, go) = slow_file(&mut h, &paths[0]);
    insert_files(&mut h, paths.clone());
    go.send(()).unwrap();
    all_in(&mut h);
    assert_eq!(hist_labels(&h)[before.1.len()..], ["Insert Files"], "the one read later is in it");
    assert_eq!(clip_counts(&h), [0, 1, 1, 1, 1]);
    h.app.undo();
    assert_eq!(ids(&h), before.0, "one Undo takes it all back");
    h.app.redo();
    assert_eq!(clip_counts(&h), [0, 1, 1, 1, 1]);
    let _ = std::fs::remove_dir_all(&d);
}

/// The rules of `App::place_files`, one by one: a file that is read already, being read, failing,
/// offline or asked about, on its own new track, while the person undoes and redoes, switches
/// sessions, closes or saves this one, moves or deletes the track, puts a second file on it, or an
/// assistant changes it. In the end the file is on its own track, or nowhere, and every other track is as
/// it was; nothing waits and no question is left.
#[test]
fn files_go_where_they_belong_whatever_happens_meanwhile() {
    let d = temp("walk");
    for kind in ["read", "being read", "failing", "offline", "asked"] {
        for event in ["nothing", "undo, redo", "switch", "close", "save", "move", "delete, undo", "delete", "second file", "assistant"] {
            let case = format!("{kind}, {event}");
            let _ = std::fs::remove_file(d.join("0.wav"));
            let (mut h, _) = grouped(2, &[0], |_| ());
            put_clip(h.app.session.as_mut().unwrap(), 1, 2.0);
            let rate = sess(&h).rate;
            let paths = wav_files(&h, &d, 2, &|i| if i == 0 && kind == "asked" { rate / 2 } else { rate });
            h.app.open_path(&paths[1]);
            crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
            let second = h.app.file_at(&paths[1]).unwrap();
            let (go, gate) = std::sync::mpsc::channel();
            let file = if kind == "offline" {
                h.app.add_offline(paths[0].clone(), rate)
            } else {
                h.app.open_path(&paths[0]);
                crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
                h.app.file_at(&paths[0]).unwrap()
            };
            if matches!(kind, "being read" | "failing" | "offline") {
                h.app.imports.start_after(file, paths[0].clone(), gate);
            }
            h.app.mode = crate::app::Mode::Multitrack;
            h.app.session.as_mut().unwrap().tracks[1].clips[0].file_id = second;
            h.app.session_push("Before");
            let at_start = ids(&h);
            h.app.place_file(file, crate::app::NEW_TRACK, 1.0);
            let own = *ids(&h).last().unwrap();
            assert!(!at_start.contains(&own), "{case}: a track of its own at once");
            if kind == "asked" {
                asked(&mut h);
            }
            match kind {
                "failing" => std::fs::write(&paths[0], b"not a wave file at all").unwrap(),
                "offline" => std::fs::remove_file(&paths[0]).unwrap(),
                _ => {}
            }
            // (what came of it: read or failed, answered)
            let arrive = |h: &mut Harness| {
                let _ = go.send(());
                crate::tests_app::frames_until(h, 0, |h| h.app.imports.is_empty());
                h.frames(2);
                h.app.extra.dialog_queue.clear();
                if matches!(h.app.dialog, Some(Dialog::Message(..))) {
                    h.app.dialog = None;
                }
            };
            let uid = sess(&h).uid;
            let mut tracks = [at_start.clone(), vec![own]].concat();
            match event {
                "undo, redo" => {
                    h.app.undo();
                    arrive(&mut h);
                    assert_eq!(ids(&h), at_start, "{case}: undone");
                    assert!(h.app.dialog.is_none(), "{case}: nothing is asked for a track that is not there");
                    h.app.redo();
                }
                "switch" => {
                    h.app.insert_into_session_now(second, true);
                    let there = clip_counts(&h);
                    arrive(&mut h);
                    assert!(h.app.dialog.is_none() && clip_counts(&h) == there, "{case}: nothing of it here");
                    assert!(h.app.switch_session(uid), "{case}");
                }
                "close" => {
                    h.app.finish_close_after(crate::filecmds::CloseAfter::SessionAndMedia);
                    arrive(&mut h);
                    assert!(h.app.session.is_none() && h.app.pending_placements.is_empty() && h.app.dialog.is_none(), "{case}: gone with its session");
                    continue;
                }
                "save" => {
                    let p = d.join("s.acsession");
                    h.app.session.as_mut().unwrap().path = Some(p.clone());
                    h.app.save_session(false);
                    let opened = loaded(&p);
                    assert_eq!((ids(&opened), sess(&opened).tracks[2].clips.len()), (tracks.clone(), usize::from(kind == "read")), "{case}: saved with its track");
                }
                "move" => {
                    assert!(h.app.session.as_mut().unwrap().move_track_to(2, 1, None));
                    h.app.session_push("Move Track");
                    tracks.swap(1, 2);
                }
                "delete" | "delete, undo" => {
                    let k = ids(&h).iter().position(|t| *t == own).unwrap();
                    h.app.session.as_mut().unwrap().delete_track(k);
                    h.app.session_push("Delete Track");
                    arrive(&mut h);
                    assert!(ids(&h) == at_start && h.app.dialog.is_none(), "{case}: nothing without its track");
                    if event == "delete" {
                        // nothing can bring the track back: nothing waits
                        h.app.session_hist.clear();
                        h.app.session_hist_pos = 0;
                        h.app.session_push("Start");
                        h.frames(2);
                        assert!(h.app.pending_placements.is_empty() && ids(&h) == at_start, "{case}");
                        continue;
                    }
                    h.app.undo();
                }
                "second file" => h.app.place_file(second, 2, 9.0),
                "assistant" => {
                    h.app.prefs.mcp_level = 2;
                    h.app.prefs.mcp_confirm = false;
                    let ctx = h.ctx.clone();
                    // (a window waiting for the person lets no edit in)
                    let question = h.app.dialog.take();
                    let said = h.app.mcp_call("set_track", &serde_json::json!({"track": 2, "name": "Theirs", "volume_db": -4.0}), &ctx);
                    assert!(said.is_ok(), "{case}: {said:?}");
                    h.app.dialog = question;
                }
                _ => {}
            }
            arrive(&mut h);
            if kind == "asked" {
                asked(&mut h);
                answer(&mut h, 3);
            }
            all_in(&mut h);
            let lands = !matches!(kind, "failing" | "offline");
            assert_eq!(ids(&h), tracks, "{case}: every track is there, in its place: {}", h.app.status);
            let t = sess(&h).tracks.iter().find(|t| t.id == own).unwrap();
            let mut on: Vec<(u64, f64)> = t.clips.iter().map(|c| (c.file_id, c.start)).collect();
            on.sort_by(|a, b| a.1.total_cmp(&b.1));
            let mut want = vec![];
            if lands {
                want.push((file, 1.0));
            }
            if event == "second file" {
                want.push((second, 9.0));
            }
            assert_eq!(on, want, "{case}: {}", h.app.status);
            assert!(t.stereo, "{case}: a stereo file's track");
            if event == "assistant" {
                assert_eq!((t.name.as_str(), t.volume_db), ("Theirs", -4.0), "{case}: its edit stays");
            }
            if lands {
                let c = t.clips.iter().find(|c| c.file_id == file).unwrap();
                // (the one asked about, kept as it is, plays at twice the speed)
                let (speed, len) = if kind == "asked" { (2.0, 0.5) } else { (1.0, 0.5) };
                assert!(c.speed == speed && (c.len - len).abs() < 1e-3, "{case}: {} at {}", c.len, c.speed);
            } else {
                assert!(h.app.status.starts_with("0.wav") && h.app.status.ends_with("its track stays") || event == "second file" || event == "switch", "{case}: {}", h.app.status);
            }
            assert!(sess(&h).tracks.iter().filter(|t| t.id != own).map(|t| t.clips.len()).sum::<usize>() == 1, "{case}: no other track has it");
            assert!(h.app.dialog.is_none(), "{case}");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #983: a drag whose track is removed under it is over with the mouse button.
#[test]
fn issue983_a_drag_ends_with_the_button_though_its_track_is_gone() {
    use crate::ui_multi::MDrag;
    for what in ["border", "colour strip"] {
        let mut h = border_session(&[PLAIN; 3], |_| ());
        let at = if what == "border" { crate::tests_app::border_spot(&h, 2, false) } else { track_strip(&h, 2) };
        h.frames_with(2, vec![egui::Event::PointerMoved(at)]);
        h.frames_with(1, vec![primary(at, true)]);
        h.frames_with(2, vec![egui::Event::PointerMoved(at + vec2(0.0, 20.0))]);
        assert!(h.app.multi_drag.drag != MDrag::None, "{what}: (held)");
        h.app.session.as_mut().unwrap().delete_track(2);
        h.app.session_push("Delete Track");
        h.frames(2);
        assert!(h.app.multi_drag.drag != MDrag::None, "{what}: (the button is still down)");
        h.frames_with(1, vec![primary(at + vec2(0.0, 20.0), false)]);
        h.frames(2);
        assert!(h.app.multi_drag.drag == MDrag::None, "{what}: over");
    }
}

/// ISSUES #984: tracks and clips with the same id in a session file get ids of their own when it is
/// opened; the first of them keeps it, a clip stays in its group, and new ids differ from all.
#[test]
fn issue984_repeated_ids_in_a_file_are_repaired() {
    let d = temp("ids984");
    let path = d.join("s.acsession");
    let (mut h, _) = grouped(3, &[0], |s| {
        let (a, b) = (put_clip(s, 0, 0.0), put_clip(s, 1, 0.0));
        let g = s.id();
        s.groups.insert(a, g);
        s.groups.insert(b, g);
        s.tracks[2].clips.push(Clip::test(a, 1, 7.0, 1.0));
        s.tracks[2].id = s.tracks[1].id;
    });
    // (their sound: an open file)
    h.app.open_path(&wav_of(&h, &d, "snd.wav", 2));
    crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
    let snd = h.app.current.unwrap();
    let s = h.app.session.as_mut().unwrap();
    s.tracks.iter_mut().flat_map(|t| &mut t.clips).for_each(|c| c.file_id = snd);
    s.path = Some(path.clone());
    h.app.save_session(false);
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).expect("saved")).unwrap();
    let h = loaded(&path);
    let s = sess(&h);
    let was: Vec<u64> = v["tracks"].as_array().unwrap().iter().map(|t| t["id"].as_u64().unwrap()).collect();
    assert_eq!(was[1], was[2], "(the same id twice)");
    let clips: Vec<u64> = s.tracks.iter().flat_map(|t| &t.clips).map(|c| c.id).collect();
    assert_eq!(clips.len(), 3, "(the clips are there)");
    let all: Vec<u64> = ids(&h).into_iter().chain(clips.iter().copied()).collect();
    let new = s.clone().id();
    assert_eq!(ids(&h)[..2], was[..2], "the first one keeps it");
    assert_eq!(all.iter().chain([&new]).collect::<std::collections::HashSet<_>>().len(), all.len() + 1, "each its own: {all:?}, {new}");
    assert_eq!(s.groups.get(&clips[2]), s.groups.get(&clips[0]), "still in its group");
    let _ = std::fs::remove_dir_all(&d);
}

/// The open session saved to `path` with its clips on a sound of `d`, and opened again.
fn saved_and_opened(h: &mut Harness, d: &std::path::Path, path: &std::path::Path) -> Harness {
    h.app.open_path(&wav_of(h, d, "snd.wav", 2));
    crate::tests_app::frames_until(h, 0, |h| h.app.imports.is_empty());
    let snd = h.app.current.unwrap();
    let s = h.app.session.as_mut().unwrap();
    s.tracks.iter_mut().flat_map(|t| &mut t.clips).for_each(|c| c.file_id = snd);
    s.path = Some(path.to_path_buf());
    h.app.save_session(false);
    let mut h = loaded(path);
    crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
    h
}

/// ISSUES #991: what is left of a deleted clip in the clip groups of a saved session gives no clip
/// made after it is opened a place in that group, nor a clip whose repeated id is repaired.
#[test]
fn issue991_a_new_clip_is_in_no_old_group() {
    let d = temp("groups991");
    for repeated in [false, true] {
        let (mut h, _) = grouped(3, &[0], |_| ());
        let s = h.app.session.as_mut().unwrap();
        let (a, b) = (put_clip(s, 0, 0.0), put_clip(s, 1, 0.0));
        let g = s.id();
        // (split, its right half in the group too, and that half deleted)
        let half = put_clip(s, 1, 6.0);
        for c in [a, b, half] {
            s.groups.insert(c, g);
        }
        s.tracks[1].clips.pop();
        if repeated {
            let lone = put_clip(s, 2, 0.0);
            s.tracks[2].clips.push(Clip::test(lone, 1, 9.0, 1.0));
            // (the deleted half's id is the highest again)
            s.groups.insert(lone + 1, g);
        }
        let mut h = saved_and_opened(&mut h, &d, &d.join("s.acsession"));
        let file = h.app.files[0].id;
        h.app.add_clip_at(file, 2, 20.0);
        let s = sess(&h);
        let new = s.tracks[2].clips.last().unwrap().id;
        assert!(s.tracks[2].clips.iter().all(|c| !s.groups.contains_key(&c.id)), "repeated {repeated}: {new} in {:?}", s.groups);
        assert_eq!(s.groups, [(a, g), (b, g)].into(), "repeated {repeated}: the group itself stays as it was");
        assert!(![a, b, g].contains(&new), "repeated {repeated}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #992: where a track and a bus of a session file have the same id, the bus keeps it: the
/// outputs and sends that name it still reach it, and the session sounds as it did.
#[test]
fn issue992_a_bus_with_a_repeated_id_keeps_its_sound() {
    let d = temp("bus992");
    let sound = |damaged: &str| {
        let (mut h, _) = grouped(3, &[0], |s| {
            for k in 0..3 {
                put_clip(s, k, 0.1 * k as f64);
            }
            let bus = s.add_bus();
            let second = s.add_bus();
            let to = Session::bus_name_for(s.tracks[bus].id);
            s.tracks[bus].rack = vec![crate::dsp::EffectSlot::new(crate::dsp::Effect::FftFilter { points: vec![(100.0, -30.0), (5000.0, 0.0)] })];
            s.tracks[second].volume_db = -12.0;
            s.tracks[1].io.output = to.clone();
            s.tracks[2].send.target = to;
            s.tracks[2].send.on = true;
            s.tracks[2].send.level_db = 0.0;
            match damaged {
                "a track before it" => s.tracks[0].id = s.tracks[bus].id,
                "a second bus" => s.tracks[second].id = s.tracks[bus].id,
                _ => {}
            }
        });
        let h = saved_and_opened(&mut h, &d, &d.join("s.acsession"));
        let s = sess(&h);
        assert_eq!(ids(&h).iter().collect::<std::collections::HashSet<_>>().len(), 5, "{damaged}: each its own id");
        assert!(!s.route_label(&s.tracks[1].io.output).contains("missing"), "{damaged}: {}", s.route_label(&s.tracks[1].io.output));
        let mix = s.snapshot(&|id| h.app.file(id).map(|f| f.data.clone()));
        crate::session::mixdown(&mix, s.rate, 0.0, 1.0).ch
    };
    let whole = sound("nothing");
    assert!(whole.iter().flatten().any(|v| v.abs() > 1e-3), "(something is heard)");
    for damaged in ["a track before it", "a second bus"] {
        assert!(sound(damaged) == whole, "{damaged}: it sounds as before");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #993: a file whose Sample Rate Mismatch question is cancelled is left out at once, said so,
/// and has no part in the next file's question.
#[test]
fn issue993_a_cancelled_question_is_over() {
    let d = temp("cancel993");
    for escape in [false, true] {
        let (mut h, _) = grouped(1, &[0], |_| ());
        let rate = sess(&h).rate;
        let paths = wav_files(&h, &d, 2, &|_| rate / 2);
        let (_, go) = slow_file(&mut h, &paths[0]);
        insert_files(&mut h, paths.clone());
        asked(&mut h);
        let about = |h: &Harness| match &h.app.dialog {
            Some(Dialog::RateMismatch { waiting, .. }) => waiting.name.clone(),
            _ => String::new(),
        };
        assert_eq!(about(&h), "1.wav");
        go.send(()).unwrap();
        crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
        h.frames(2);
        assert_eq!(about(&h), "1.wav", "(one question at a time)");
        if escape {
            press_keys(&mut h, egui::Key::Escape, egui::Modifiers::NONE);
        } else {
            h.app.cancel_dialog();
        }
        assert_eq!(h.app.pending_placements.len(), 1, "escape {escape}: left out where the question closes");
        assert_eq!(h.app.status, "1.wav was not inserted, its track stays");
        asked(&mut h);
        assert_eq!(about(&h), "0.wav");
        // the cancelled one's track goes: the question of the other stays
        let last = sess(&h).tracks.len() - 1;
        h.app.session.as_mut().unwrap().delete_track(last);
        h.app.session_push("Delete Track");
        h.frames(3);
        assert_eq!(about(&h), "0.wav", "escape {escape}: still asked");
        answer(&mut h, 3);
        all_in(&mut h);
        assert_eq!(clip_names(&h).last().unwrap(), &["0"], "escape {escape}: {}", h.app.status);
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// A new track over the first one, as an edit that is not the person's makes it.
fn track_comes_in_above(h: &mut Harness) {
    let s = h.app.session.as_mut().unwrap();
    let at = s.add_track(true);
    let t = s.tracks.remove(at);
    s.tracks.insert(0, t);
    s.touch();
    h.app.session_push("Add Track");
}

/// ISSUES #969: what the person holds on a track (the volume in its header, its fader in the Mixer,
/// the border under it) or types there (its name) stays that track's while a slow file lands and
/// while a track comes in above; no other track takes it over.
#[test]
fn issue969_a_held_control_stays_with_its_track() {
    let d = temp("held969");
    for what in ["header volume", "Mixer fader", "border", "name"] {
        let mut h = border_session(&[PLAIN; 3], |s| s.tracks[2].name = "Held".into());
        let rate = sess(&h).rate;
        let paths = wav_files(&h, &d, 1, &|_| rate);
        let (_, go) = slow_file(&mut h, &paths[0]);
        h.app.place_files(&[h.app.file_at(&paths[0]).unwrap()], crate::app::NEW_TRACK, 0.0, false);
        h.frames(3);
        let own = ids(&h)[2];
        let row = track_row(&h, 2);
        let text = |h: &mut Harness, t: &str, keep: &dyn Fn(Rect) -> bool| {
            h.painted_texts().into_iter().filter(|(p, r)| p == t && keep(*r)).map(|(_, r)| r).next().unwrap_or_else(|| panic!("{what}: {t}"))
        };
        let left = geo(&h).1.left();
        // (where to press, and which way to pull)
        let (at, pull) = match what {
            "header volume" => (text(&mut h, "+0.0", &|r| row.contains(r.center()) && r.center().x < left).center(), vec2(30.0, 0.0)),
            "name" => (text(&mut h, "Held", &|r| row.contains(r.center()) && r.center().x < left).center(), vec2(0.0, 0.0)),
            "border" => (crate::tests_app::border_spot(&h, 2, false), vec2(0.0, 30.0)),
            _ => {
                let ctx = h.ctx.clone();
                h.app.exec("view.mixer", &ctx).unwrap();
                h.frames(3);
                let name = text(&mut h, "Held", &|_| true);
                let six = text(&mut h, "+6", &|r| (name.center().x - 52.0..name.center().x).contains(&r.left()));
                (pos2(six.right() + 17.0, six.center().y), vec2(0.0, 30.0))
            }
        };
        let state = |h: &Harness| -> Vec<(u64, f32, f32, String)> { sess(h).tracks.iter().map(|t| (t.id, t.volume_db, t.height, t.name.clone())).collect() };
        let before = state(&h);
        let changed = |h: &Harness| {
            let now = state(h);
            now.iter().filter(|t| before.iter().any(|b| b.0 == t.0 && b != *t)).map(|t| t.0).collect::<Vec<_>>()
        };
        let pull_on = |h: &mut Harness, k: f32| match what {
            "name" => h.frames_with(2, vec![egui::Event::Text("x".into())]),
            _ => h.frames_with(2, vec![egui::Event::PointerMoved(at + pull * k)]),
        };
        h.frames_with(2, vec![egui::Event::PointerMoved(at)]);
        h.frames_with(1, vec![primary(at, true)]);
        if what == "name" {
            h.frames_with(2, vec![primary(at, false)]);
        }
        pull_on(&mut h, 1.0);
        assert_eq!(changed(&h), [own], "{what}: (held)");
        // the slow file lands
        go.send(()).unwrap();
        crate::tests_app::frames_until(&mut h, 0, |h| h.app.pending_placements.is_empty());
        assert_eq!((clip_names(&h), ids(&h)[..3].to_vec()), (vec![vec![], vec![], vec![], vec!["0".to_string()]], before[..3].iter().map(|b| b.0).collect()), "{what}: at the end");
        let was = state(&h);
        pull_on(&mut h, 1.5);
        assert_ne!(state(&h)[2], was[2], "{what}: still held after the file landed");
        track_comes_in_above(&mut h);
        h.frames(2);
        let was = state(&h);
        pull_on(&mut h, 2.0);
        assert_ne!(state(&h)[3], was[3], "{what}: still held after a track came in above");
        assert_eq!(changed(&h), [own], "{what}: no other track's changes");
        if what != "name" {
            h.frames_with(3, vec![primary(at + pull * 2.0, false)]);
            assert_eq!(changed(&h), [own], "{what}: nor when it is let go");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #971: a relink in one session reaches the others that are open: their clips, their undo
/// steps' and the files on their way into them; and the length asked for is what all of them need.
/// A file on its way into a session put aside is not closed.
#[test]
fn issue971_a_relink_reaches_the_sessions_put_aside() {
    let d = temp("relink971");
    let (mut h, _) = grouped(2, &[0], |_| ());
    let rate = sess(&h).rate;
    let paths = wav_files(&h, &d, 2, &|_| rate);
    h.app.open_path(&paths[1]);
    crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
    let other = h.app.file_at(&paths[1]).unwrap();
    // the first session: a clip of the missing file, one only an undo step has, and one on its way
    let kick = h.app.add_offline(paths[0].clone(), rate);
    let s = h.app.session.as_mut().unwrap();
    s.tracks[0].clips = vec![Clip::test(901, kick, 0.0, 0.4), Clip::test(902, kick, 5.0, 9.0)];
    h.app.session_push("With It");
    h.app.session.as_mut().unwrap().tracks[0].clips.pop();
    h.app.session_push("Without It");
    let (go, gate) = std::sync::mpsc::channel();
    h.app.imports.start_after(kick, paths[0].clone(), gate);
    h.app.place_file(kick, 1, 0.0);
    let first = sess(&h).uid;
    h.app.insert_into_session_now(other, true);
    assert_ne!(sess(&h).uid, first, "(another session)");
    // closed from here: it stays, as the other session waits for it
    h.app.extra.parked[0].session.tracks[0].clips[0].file_id = 7777;
    let hist = std::mem::take(&mut h.app.extra.parked[0].hist);
    h.app.close_file(kick);
    assert!(h.app.file(kick).is_some(), "a file on its way into a session put aside stays open");
    h.app.dialog = None;
    h.app.extra.parked[0].hist = hist;
    h.app.extra.parked[0].session.tracks[0].clips[0].file_id = kick;
    // too short for a clip of the session put aside
    h.app.extra.parked[0].session.tracks[0].clips[0].len = 3.0;
    let e = h.app.relink_file(kick, &paths[1], true).expect_err("too short for the other session");
    assert!(e.contains("3.00 s"), "{e}");
    h.app.extra.parked[0].session.tracks[0].clips[0].len = 0.4;
    h.app.relink_file(kick, &paths[1], true).expect("relinked");
    assert!(h.app.file(kick).is_none(), "the placeholder closes");
    let _ = go.send(());
    assert!(h.app.switch_session(first));
    all_in(&mut h);
    let on = |h: &Harness| sess(h).tracks.iter().map(|t| t.clips.iter().map(|c| c.file_id).collect::<Vec<_>>()).collect::<Vec<_>>();
    assert_eq!(on(&h), [vec![other], vec![other]], "its clip, and the one that waited: {}", h.app.status);
    while hist_labels(&h).last().unwrap() != "With It" {
        h.app.undo();
    }
    assert_eq!(on(&h)[0], [other, other], "Undo brings back clips of the open file");
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #972: a session made for a file still being read has the file's sample rate and bit depth,
/// with nothing asked, whichever way it was made; with something else in it by then the question
/// comes.
#[test]
fn issue972_a_session_made_for_a_file_is_in_its_format() {
    let d = temp("own972");
    let p = d.join("long.wav");
    crate::audio::save_wav(&p, &crate::audio::AudioData { rate: 44_100, ch: vec![vec![0.1; 22_050]; 2] }, 16, false).unwrap();
    for way in ["new session", "Files panel", "Insert Files", "filled meanwhile", "read already"] {
        let mut h = Harness::new(false, false);
        h.frames(2);
        match way {
            "Insert Files" => insert_files(&mut h, vec![p.clone()]),
            _ => {
                h.app.open_path(&p);
                let id = h.app.file_at(&p).expect("open");
                if way == "read already" {
                    crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
                }
                assert_eq!(h.app.imports.is_pending(id), way != "read already", "({way})");
                if way == "Files panel" { h.app.insert_into_multitrack(id) } else { h.app.insert_into_session_now(id, true) }
            }
        }
        if way == "filled meanwhile" {
            put_clip(h.app.session.as_mut().unwrap(), 3, 0.0);
            crate::tests_app::frames_until(&mut h, 0, |h| h.app.dialog.is_some());
            assert!(matches!(h.app.dialog, Some(Dialog::RateMismatch { .. })), "{way}: it is asked");
            assert_eq!(sess(&h).rate, 48_000, "{way}");
            continue;
        }
        all_in(&mut h);
        assert!(h.app.dialog.is_none(), "{way}: nothing to ask");
        assert_eq!((sess(&h).rate, sess(&h).bits, clip_counts(&h).iter().sum::<usize>()), (44_100, 16, 1), "{way}: {}", h.app.status);
        assert_eq!(h.app.file(h.app.file_at(&p).unwrap()).unwrap().data.rate, 44_100, "{way}: the file is as it was");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #962: nothing goes into the session while the Save Changes question about it is up: with
/// Cancel the file lands then, with Don't Save it goes nowhere.
#[test]
fn issue962_no_file_lands_behind_the_save_question() {
    let d = temp("question962");
    for stays in [true, false] {
        let (mut h, _) = grouped(1, &[0], |_| ());
        h.app.screenshot = None;
        let rate = sess(&h).rate;
        let paths = wav_files(&h, &d, 2, &|_| rate);
        let (slow, go) = slow_file(&mut h, &paths[0]);
        h.app.place_file(slow, 0, 0.0);
        put_clip(h.app.session.as_mut().unwrap(), 0, 20.0);
        h.app.session_push("A Change");
        h.app.close_with_prompt(crate::filecmds::CloseAfter::SessionAndMedia);
        h.frames(2);
        assert!(h.app.question_up(), "(the question is up)");
        let before = hist_labels(&h);
        go.send(()).unwrap();
        crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
        h.frames(3);
        assert_eq!((clip_counts(&h), hist_labels(&h)), (vec![1], before.clone()), "nothing lands behind the question");
        if stays {
            press_keys(&mut h, egui::Key::Escape, egui::Modifiers::NONE);
            h.frames(3);
            assert!(!h.app.question_up());
            // (in the insert's own step: ISSUES #1054)
            assert_eq!((clip_counts(&h), hist_labels(&h)), (vec![2], before), "Cancel: it lands now");
        } else {
            let no = crate::tests_app::find_all_named(&mut h, "Don't Save").into_iter().next().expect("the button");
            h.click(no.center());
            h.frames(3);
            assert!(h.app.session.is_none() && h.app.pending_placements.is_empty(), "closed, and the file went nowhere");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #964 (of #957): audio opened together with a session goes on new tracks after its own, in
/// the order given, the first one slow to read.
#[test]
fn issue964_a_sessions_files_are_in_their_order() {
    let d = temp("with964");
    let path = d.join("s.acsession");
    let (h, _) = grouped(2, &[0], |_| ());
    saved(sess(&h).clone(), &path);
    let mut h = Harness::new(false, false);
    let rate = crate::audio::AudioData { rate: 48_000, ch: vec![] }.rate;
    let make = |i: usize| {
        let p = d.join(format!("{i}.wav"));
        crate::audio::save_wav(&p, &crate::audio::AudioData { rate, ch: vec![vec![0.1; 24_000]; 2] }, 32, true).unwrap();
        p
    };
    let paths = vec![make(0), make(1)];
    let (_, go) = slow_file(&mut h, &paths[0]);
    h.app.open_session_with(&path, paths.clone());
    crate::tests_app::frames_until(&mut h, 0, |h| h.app.pending_placements.len() == 1);
    assert_eq!(clip_names(&h)[2..], [&[][..], &["1"]], "{}", h.app.status);
    go.send(()).unwrap();
    all_in(&mut h);
    assert_eq!(clip_names(&h)[2..], [["0"], ["1"]]);
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #957 to #982 together: four files at once on new tracks (two slow, one read, one asked
/// about), and meanwhile their group is deleted or folded, another session is opened with one of the
/// same files and closed again, or the Save Changes question comes while the Sample Rate Mismatch
/// question is up. Each file ends on its own track, in the files' order; nothing lands elsewhere.
#[test]
fn issue961_late_files_through_groups_sessions_and_questions() {
    let d = temp("late-all");
    for event in ["nothing", "group deleted, undone", "group folded", "another session", "save question, Cancel", "save question, Don't Save"] {
        let (mut h, _) = grouped(2, &[0], |_| ());
        h.app.screenshot = None;
        let rate = sess(&h).rate;
        let paths = wav_files(&h, &d, 4, &|i| if i == 2 { rate / 2 } else { rate });
        for p in &paths {
            h.app.open_path(p);
        }
        crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
        let files: Vec<u64> = paths.iter().map(|p| h.app.file_at(p).unwrap()).collect();
        let mut gates = vec![];
        for k in [0, 3] {
            let (go, gate) = std::sync::mpsc::channel();
            h.app.imports.start_after(files[k], paths[k].clone(), gate);
            gates.push(go);
        }
        h.app.mode = crate::app::Mode::Multitrack;
        let below = pos2(geo(&h).1.left() + 300.0, track_row(&h, 1).bottom() + 30.0);
        h.app.files_drop_rects.clear();
        h.frames_with_drop(below, paths.clone());
        asked(&mut h);
        let all = ids(&h);
        let own = all[2..].to_vec();
        assert_eq!(clip_names(&h)[2..], [&[][..], &["1"], &[], &[]], "{event}: the one read is in");
        let s = h.app.session.as_mut().unwrap();
        let g = s.group_tracks(&own[1..]).unwrap();
        h.app.session_push("Group Tracks");
        let uid = sess(&h).uid;
        match event {
            "group deleted, undone" => {
                h.app.dialog_commit(&Dialog::DeleteGroup { group: g, tracks: true });
                h.frames(2);
                assert!(h.app.dialog.is_none(), "{event}: nothing is asked for a track that is gone");
                gates[1].send(()).unwrap();
                crate::tests_app::frames_until(&mut h, 0, |h| !h.app.imports.is_pending(files[3]));
                h.frames(2);
                assert_eq!(clip_names(&h)[2..], [Vec::<String>::new()], "{event}: nor put anywhere else");
                h.app.undo();
                asked(&mut h);
            }
            "group folded" => {
                h.app.session.as_mut().unwrap().set_group_folded(g, true);
            }
            "another session" => {
                let p = d.join("other.acsession");
                saved(Session::new("Other", rate, 1), &p);
                h.app.open_one_session(&p, vec![paths[1].clone()]);
                assert_ne!(sess(&h).uid, uid, "{event}");
                for go in &gates {
                    go.send(()).unwrap();
                }
                crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
                h.frames(3);
                assert_eq!(clip_names(&h), [&[][..], &["1"]], "{event}: only its own file");
                assert!(h.app.dialog.is_none(), "{event}: nothing is asked here");
                h.app.finish_close_after(crate::filecmds::CloseAfter::SessionAndMedia);
                h.frames(2);
                assert_eq!(sess(&h).uid, uid, "{event}: the first one is back");
                asked(&mut h);
            }
            "nothing" => {}
            _ => {
                h.app.close_with_prompt(crate::filecmds::CloseAfter::SessionAndMedia);
                h.frames(2);
                for go in &gates {
                    go.send(()).unwrap();
                }
                crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
                h.frames(3);
                assert!(h.app.question_up(), "{event}: (waits behind the other question)");
                assert_eq!(clip_names(&h)[2..], [&[][..], &["1"], &[], &[]], "{event}: nothing lands");
                answer(&mut h, 3);
                h.frames(3);
                assert_eq!(clip_names(&h)[2..], [&[][..], &["1"], &["2"], &[]], "{event}: only the one answered");
                if event.ends_with("Don't Save") {
                    let no = crate::tests_app::find_all_named(&mut h, "Don't Save").into_iter().next().expect("the button");
                    h.click(no.center());
                    h.frames(3);
                    assert!(h.app.session.is_none() && h.app.pending_placements.is_empty() && h.app.dialog.is_none(), "{event}");
                    continue;
                }
                press_keys(&mut h, egui::Key::Escape, egui::Modifiers::NONE);
                h.frames(3);
            }
        }
        for go in &gates {
            let _ = go.send(());
        }
        crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
        h.frames(2);
        if !event.starts_with("save") {
            asked(&mut h);
            answer(&mut h, 3);
        }
        all_in(&mut h);
        assert_eq!(ids(&h), all, "{event}: every track in its place");
        assert_eq!(clip_names(&h)[..2], [Vec::<String>::new(), vec![]], "{event}");
        assert_eq!(clip_names(&h)[2..], [["0"], ["1"], ["2"], ["3"]], "{event}: {}", h.app.status);
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// A clip being dragged while a slow file goes in: one Undo after the drop takes the whole move back.
/// (ISSUES #1053: the file had an undo step of its own, with the clip half-way.)
#[test]
fn issue961_a_late_file_leaves_a_drag_one_step() {
    let d = temp("drag961");
    let mut id = 0;
    let (mut h, _) = grouped(3, &[1, 2], |s| id = put_clip(s, 0, 1.0));
    h.app.snapping = false;
    h.app.tool = crate::app::Tool::Move;
    let rate = sess(&h).rate;
    let paths = wav_files(&h, &d, 1, &|_| rate);
    let (slow, go) = slow_file(&mut h, &paths[0]);
    h.app.place_file(slow, crate::app::NEW_TRACK, 0.0);
    h.frames(2);
    let (_, lanes, _) = geo(&h);
    let view = sess(&h).view;
    let x = |t: f64| lanes.left() + (((t - view.0) / (view.1 - view.0)) as f32) * lanes.width();
    let y = track_row(&h, 0).top() + 9.0;
    let start = |h: &Harness| {
        let (t, c) = sess(h).find_clip(id).unwrap();
        sess(h).tracks[t].clips[c].start
    };
    h.frames_with(2, vec![egui::Event::PointerMoved(pos2(x(3.0), y))]);
    h.frames_with(1, vec![primary(pos2(x(3.0), y), true)]);
    h.frames_with(2, vec![egui::Event::PointerMoved(pos2(x(5.0), y))]);
    go.send(()).unwrap();
    crate::tests_app::frames_until(&mut h, 0, |h| h.app.pending_placements.is_empty());
    assert!(start(&h) > 1.5, "(held half-way)");
    h.frames_with(2, vec![egui::Event::PointerMoved(pos2(x(8.0), y))]);
    h.frames_with(1, vec![primary(pos2(x(8.0), y), false)]);
    h.frames(3);
    h.app.undo();
    h.frames(2);
    let _ = std::fs::remove_dir_all(&d);
    assert!((start(&h) - 1.0).abs() < 1e-6, "one Undo takes the whole move back: at {}", start(&h));
}

/// ISSUES #1053: the same with a fader that is held while the file comes in.
#[test]
fn issue1053_a_late_file_leaves_a_held_fader_one_step() {
    let d = temp("fader1053");
    let (mut h, _) = grouped(1, &[0], |_| ());
    let rate = sess(&h).rate;
    let paths = wav_files(&h, &d, 1, &|_| rate);
    let (slow, go) = slow_file(&mut h, &paths[0]);
    h.app.place_file(slow, crate::app::NEW_TRACK, 0.0);
    h.frames(2);
    let steps = h.app.session_hist.len();
    let at = pos2(2.0, 2.0);
    let hold = |h: &mut Harness, db: f32| {
        let s = h.app.session.as_mut().unwrap();
        s.tracks[0].volume_db = db;
        s.touch();
        h.frames(2);
    };
    h.frames_with(1, vec![egui::Event::PointerMoved(at), primary(at, true)]);
    hold(&mut h, -3.0);
    go.send(()).unwrap();
    crate::tests_app::frames_until(&mut h, 0, |h| h.app.pending_placements.is_empty());
    hold(&mut h, -9.0);
    h.frames_with(1, vec![primary(at, false)]);
    h.frames(3);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!((h.app.session_hist.len(), clip_counts(&h)), (steps + 1, vec![0, 1]), "{:?}", hist_labels(&h));
    h.app.undo();
    assert_eq!((sess(&h).tracks[0].volume_db, clip_counts(&h)), (0.0, vec![0, 1]), "one Undo takes the fader back, and the file stays");
}

/// A late file whose track was folded or hidden meanwhile is not selected, so Delete leaves it.
/// (ISSUES #1052)
#[test]
fn issue943_a_late_file_off_screen_is_not_selected() {
    let d = temp("fold943");
    let mut bad = vec![];
    for hidden in [false, true] {
        let (mut h, _) = grouped(2, &[0], |_| ());
        let rate = sess(&h).rate;
        let paths = wav_files(&h, &d, 1, &|_| rate);
        let (slow, go) = slow_file(&mut h, &paths[0]);
        h.app.place_file(slow, crate::app::NEW_TRACK, 0.0);
        let own = ids(&h)[2];
        if hidden {
            exec(&mut h, "tracks.hide_all").unwrap();
        } else {
            let s = h.app.session.as_mut().unwrap();
            s.group_tracks(&[own]).unwrap();
            h.app.session_push("Group Tracks");
            exec(&mut h, "track.group_fold_all").unwrap();
        }
        h.frames(2);
        go.send(()).unwrap();
        all_in(&mut h);
        h.frames(2);
        let sel = sess(&h).selected_clip;
        press_keys(&mut h, egui::Key::Delete, Default::default());
        h.frames(2);
        bad.push((hidden, sel, clip_counts(&h)));
    }
    let _ = std::fs::remove_dir_all(&d);
    assert!(bad.iter().all(|b| b.1.is_none() && b.2[2] == 1), "{bad:?}");
}

/// An edit undone to compare can still be redone after a slow file went in meanwhile.
/// (ISSUES #1054)
#[test]
fn issue979_a_late_file_keeps_redo() {
    let d = temp("redo979");
    let (mut h, _) = grouped(1, &[0], |_| ());
    let rate = sess(&h).rate;
    let paths = wav_files(&h, &d, 1, &|_| rate);
    let (slow, go) = slow_file(&mut h, &paths[0]);
    h.app.place_file(slow, crate::app::NEW_TRACK, 0.0);
    h.app.session.as_mut().unwrap().tracks[0].volume_db = -3.0;
    h.app.session_push("Track Volume");
    h.app.undo();
    go.send(()).unwrap();
    all_in(&mut h);
    h.app.redo();
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(sess(&h).tracks[0].volume_db, -3.0, "{:?}", hist_labels(&h));
}

/// ISSUES #941: a clip dragged over a folded group's header keeps its own row, and over an open
/// one's goes to the group's first track on screen.
#[test]
fn issue941_a_clip_dragged_onto_a_group_header() {
    for folded in [true, false] {
        let mut id = 0;
        let (mut h, _) = grouped(5, &[1, 2, 3], |s| {
            s.tracks[1].hidden = true;
            id = put_clip(s, 4, 1.0);
            let g = s.track_groups[0].id;
            s.set_group_folded(g, folded);
        });
        h.app.snapping = false;
        h.app.tool = crate::app::Tool::Move;
        h.frames(2);
        let (_, lanes, _) = geo(&h);
        let view = sess(&h).view;
        let x = lanes.left() + (((3.0 - view.0) / (view.1 - view.0)) as f32) * lanes.width();
        let from = pos2(x, track_row(&h, 4).top() + 9.0);
        let to = pos2(x, group_row(&h, 0).center().y);
        drag_path(&mut h, &[from, to]);
        assert_eq!(sess(&h).tracks.len(), 5, "folded {folded}: no new track");
        assert_eq!(sess(&h).find_clip(id).unwrap().0, if folded { 4 } else { 2 }, "folded {folded}");
    }
}

/// ISSUES #944: a track hidden with its eye in the Tracks panel is let go with its clips.
#[test]
fn issue944_the_eye_lets_go_of_the_track() {
    let mut clip = 0;
    let (mut h, _) = grouped(3, &[0], |s| {
        clip = put_clip(s, 1, 1.0);
        s.tracks[1].name = "Eyed".into();
        s.picked_tracks = vec![s.tracks[1].id];
        s.selected_clips = vec![clip];
        s.selected_clip = Some(clip);
    });
    h.app.show_panel(crate::workspace::PanelId::Tracks);
    h.frames(3);
    let row = track_row(&h, 1);
    let name = h.painted_texts().into_iter().find(|(t, r)| t == "Eyed" && !row.contains(r.center())).expect("its row in the panel").1;
    h.click(pos2(name.left() - 25.0, name.center().y));
    h.frames(2);
    let s = sess(&h);
    assert!(s.tracks[1].hidden, "the eye hides it");
    assert!(s.picked_tracks.is_empty() && s.selected_clips.is_empty() && s.selected_clip.is_none());
    press_keys(&mut h, egui::Key::Delete, Default::default());
    h.frames(2);
    assert_eq!((sess(&h).tracks.len(), clip_counts(&h)), (3, vec![0, 1, 0]), "Delete leaves it");
}

/// ISSUES #943: Match Clip Loudness changes no clip of a folded or hidden track.
#[test]
fn issue943_match_loudness_leaves_a_track_off_screen() {
    for hidden in [false, true] {
        let (mut h, _) = grouped(3, &[1, 2], |s| s.selected_track = 1);
        let rate = sess(&h).rate;
        let file = |h: &mut Harness, v: f32| h.app.add_file("snd.wav".into(), None, crate::audio::AudioData { rate, ch: vec![vec![v; 48_000]; 2] }, 32, true, "New File");
        let (quiet, loud) = (file(&mut h, 0.01), file(&mut h, 0.5));
        h.app.mode = crate::app::Mode::Multitrack;
        let s = h.app.session.as_mut().unwrap();
        s.tracks[1].clips = vec![Clip::test(901, quiet, 0.0, 1.0), Clip::test(902, loud, 2.0, 1.0)];
        let gains = |h: &Harness| sess(h).tracks[1].clips.iter().map(|c| c.gain_db).collect::<Vec<_>>();
        let was = gains(&h);
        if hidden {
            h.app.session.as_mut().unwrap().tracks[1].hidden = true;
        } else {
            let g = sess(&h).track_groups[0].id;
            h.app.session.as_mut().unwrap().set_group_folded(g, true);
        }
        let said = exec(&mut h, "clip.match_loudness").expect_err("refused");
        assert!(said.contains(if hidden { "hidden" } else { "folded" }), "{said}");
        assert_eq!(gains(&h), was);
        // on screen it works
        let s = h.app.session.as_mut().unwrap();
        s.tracks[1].hidden = false;
        s.track_groups[0].folded = false;
        exec(&mut h, "clip.match_loudness").unwrap();
        assert_ne!(gains(&h), was);
    }
}

/// ISSUES #960: a file held as Offline let go below the last track, from the Files panel, makes no
/// empty track for it.
#[test]
fn issue960_an_offline_file_makes_no_track() {
    let (mut h, _) = grouped(2, &[0], |_| ());
    let id = h.app.add_offline(temp("none960").join("gone.wav"), sess(&h).rate);
    h.app.mode = crate::app::Mode::Multitrack;
    h.frames(2);
    let (all, steps) = (ids(&h), hist_labels(&h));
    let p = pos2(geo(&h).1.left() + 300.0, track_row(&h, 1).bottom() + 20.0);
    h.frames_with(1, vec![egui::Event::PointerMoved(p), primary(p, true)]);
    egui::DragAndDrop::set_payload(&h.ctx, id);
    h.frames_with(2, vec![egui::Event::PointerMoved(p + vec2(3.0, 0.0))]);
    h.frames_with(1, vec![primary(p, false)]);
    h.frames(2);
    assert!(h.app.status.starts_with("gone.wav is offline: not inserted"), "{}", h.app.status);
    assert_eq!((ids(&h), hist_labels(&h)), (all, steps), "no track and no step");
}

/// Every place still waited for, in the session and its undo steps.
fn places(h: &Harness) -> usize {
    let steps = h.app.session_hist.iter().flat_map(|(_, s)| &s.tracks);
    sess(h).tracks.iter().chain(steps).map(|t| t.coming.len()).sum()
}

/// ISSUES #1053, #1054: a late file through Save, another session and back, and Undo and Redo before and after it
/// came in: it is in the insert's step alone, no step comes or goes, and the session asks to be saved again.
#[test]
fn issue1054_a_late_file_through_save_sessions_undo_and_redo() {
    let d = temp("all1054");
    for event in ["saved", "another session", "undone", "undone, redone", "track deleted", "duplicated"] {
        let (mut h, _) = grouped(1, &[0], |_| ());
        h.app.screenshot = None;
        let rate = sess(&h).rate;
        let paths = wav_files(&h, &d, 2, &|_| rate);
        let (slow, go) = slow_file(&mut h, &paths[0]);
        h.app.place_file(slow, crate::app::NEW_TRACK, 1.0);
        h.app.session.as_mut().unwrap().tracks[0].volume_db = -3.0;
        h.app.session_push("Track Volume");
        h.app.undo();
        let (steps, uid, path) = (hist_labels(&h), sess(&h).uid, d.join(format!("{}.acsession", event.replace([' ', ','], "-"))));
        match event {
            "saved" => {
                h.app.session.as_mut().unwrap().path = Some(path.clone());
                h.app.save_session(false);
                h.frames(2);
                assert!(!sess(&h).unsaved(), "(saved: {})", h.app.status);
            }
            "another session" => h.app.insert_into_session_now(slow, true),
            "undone" => h.app.undo(),
            "undone, redone" => {
                h.app.undo();
                h.app.redo();
            }
            "track deleted" => {
                h.app.session.as_mut().unwrap().delete_track(1);
                h.app.session_push("Delete Track");
            }
            _ => {
                h.app.session.as_mut().unwrap().selected_track = 1;
                exec(&mut h, "track.duplicate").unwrap();
            }
        }
        go.send(()).unwrap();
        assert!(crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty()));
        h.frames(3);
        match event {
            "saved" => {
                assert_eq!(clip_counts(&h), [0, 1]);
                assert!(sess(&h).unsaved(), "{event}: it came in after the save");
                h.app.save_session(false);
                assert_eq!(clip_names(&loaded(&path)), [vec![], vec!["0".to_string()]], "{event}");
            }
            "another session" => {
                assert_eq!(clip_counts(&h).iter().sum::<usize>(), 1, "{event}: its own");
                assert!(h.app.switch_session(uid));
                h.frames(3);
            }
            "undone" => {
                assert_eq!(clip_counts(&h), [0], "{event}: nothing comes in");
                h.app.redo();
                h.frames(2);
            }
            "track deleted" => {
                assert_eq!(clip_counts(&h), [0], "{event}");
                h.app.undo();
                h.frames(2);
            }
            "duplicated" => {
                assert_eq!(clip_counts(&h), [0, 1, 0], "{event}: on the track it was put on");
                h.app.undo();
            }
            _ => {}
        }
        assert_eq!(clip_counts(&h), [0, 1], "{event}: {}", h.app.status);
        assert_eq!((places(&h), h.app.pending_placements.len()), (0, 0), "{event}: nothing waits");
        if !["track deleted", "duplicated"].contains(&event) {
            assert_eq!(hist_labels(&h), steps, "{event}: no step more or less");
            h.app.redo();
            assert_eq!((sess(&h).tracks[0].volume_db, clip_counts(&h)), (-3.0, vec![0, 1]), "{event}: Redo is still there");
            h.app.undo();
        }
        h.app.undo();
        assert_eq!(clip_counts(&h), [0], "{event}: one Undo takes track and clip");
        h.app.redo();
        assert_eq!(clip_counts(&h), [0, 1], "{event}: and Redo brings both");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #1053, #1054: the answer to the Sample Rate Mismatch question is in the insert's step too: no step comes,
/// Redo stays, and with a missing, a broken and a refused file beside it nothing is left waiting.
#[test]
fn issue1054_an_answer_and_failed_files_keep_redo() {
    let d = temp("answer1054");
    for choice in 0..=3 {
        let (mut h, _) = grouped(1, &[0], |_| ());
        h.app.screenshot = None;
        let rate = sess(&h).rate;
        let paths = wav_files(&h, &d, 4, &|i| if i == 1 { rate / 2 } else { rate });
        let (slow, go) = slow_file(&mut h, &paths[0]);
        h.app.open_path(&paths[1]);
        let other = h.app.file_at(&paths[1]).unwrap();
        crate::tests_app::frames_until(&mut h, 0, |h| !h.app.imports.is_pending(other));
        let (broken, go_broken) = {
            h.app.open_path(&paths[2]);
            let id = h.app.file_at(&paths[2]).unwrap();
            crate::tests_app::frames_until(&mut h, 0, |h| !h.app.imports.is_pending(id));
            std::fs::write(&paths[2], b"not a wave file at all").unwrap();
            let (go, gate) = std::sync::mpsc::channel();
            h.app.imports.start_after(id, paths[2].clone(), gate);
            (id, go)
        };
        let gone = h.app.add_offline(paths[3].clone(), rate);
        h.app.mode = crate::app::Mode::Multitrack;
        h.app.place_files(&[slow, other, broken, gone], crate::app::NEW_TRACK, 0.0, false);
        assert_eq!(ids(&h).len(), 4, "no track for the one that is offline");
        h.app.session.as_mut().unwrap().tracks[0].volume_db = -3.0;
        h.app.session_push("Track Volume");
        h.app.undo();
        let steps = hist_labels(&h);
        asked(&mut h);
        answer(&mut h, choice);
        h.frames(2);
        go_broken.send(()).unwrap();
        crate::tests_app::frames_until(&mut h, 0, |h| !h.app.imports.is_pending(broken));
        h.frames(2);
        if matches!(h.app.dialog, Some(Dialog::Message(..))) {
            h.app.cancel_dialog();
        }
        assert_eq!(clip_counts(&h), [0, 0, usize::from(choice > 0), 0], "answer {choice}, one still read: {}", h.app.status);
        go.send(()).unwrap();
        crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
        h.frames(2);
        // (a session in the other file's format now: the slow one is asked about in its turn)
        if choice == 2 {
            asked(&mut h);
            answer(&mut h, 3);
            h.frames(2);
        }
        let want = vec![0, 1, usize::from(choice > 0), 0];
        assert_eq!((clip_counts(&h), places(&h), h.app.pending_placements.len()), (want.clone(), 0, 0), "answer {choice}: {}", h.app.status);
        assert_eq!(hist_labels(&h), steps, "answer {choice}: no step more or less");
        h.app.redo();
        assert_eq!((sess(&h).tracks[0].volume_db, clip_counts(&h)), (-3.0, want.clone()), "answer {choice}: Redo is still there");
        h.app.undo();
        h.app.undo();
        assert_eq!(clip_counts(&h), [0], "answer {choice}: one Undo takes it all");
        h.app.redo();
        assert_eq!(clip_counts(&h), want, "answer {choice}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// ISSUES #1052: a file that goes in at once, or that was asked about, is selected on a track on screen only.
#[test]
fn issue1052_only_a_clip_on_screen_is_selected() {
    let d = temp("sel1052");
    for (off, asks) in [(false, false), (true, false), (false, true), (true, true)] {
        let (mut h, _) = grouped(2, &[0], |_| ());
        h.app.screenshot = None;
        let rate = sess(&h).rate;
        let p = wav_files(&h, &d, 1, &|_| if asks { rate / 2 } else { rate }).remove(0);
        h.app.open_path(&p);
        crate::tests_app::frames_until(&mut h, 0, |h| h.app.imports.is_empty());
        let file = h.app.file_at(&p).unwrap();
        h.app.mode = crate::app::Mode::Multitrack;
        if off && !asks {
            h.app.session.as_mut().unwrap().tracks[1].hidden = true;
        }
        h.app.place_file(file, 1, 0.0);
        if asks {
            asked(&mut h);
            h.app.session.as_mut().unwrap().tracks[1].hidden = off;
            answer(&mut h, 3);
        }
        h.frames(2);
        assert_eq!(clip_counts(&h), [0, 1]);
        assert_eq!(sess(&h).selected_clip.is_some(), !off, "off screen {off}, asked {asks}");
        press_keys(&mut h, egui::Key::Delete, Default::default());
        h.frames(2);
        assert_eq!(clip_counts(&h), [0, usize::from(off)], "off screen {off}, asked {asks}");
    }
    let _ = std::fs::remove_dir_all(&d);
}
