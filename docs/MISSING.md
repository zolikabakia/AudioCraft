# What is still missing or unfinished (checked 2026-11-26)

A review after the craft-ui move: what AudioCraft does not do yet, what is only partly done, and
the code that is kept on purpose but could go later. Nothing here is broken; each line says what
it would take.

## Missing features

- **More than two columns a side, more than one row above the editor.** The workspace layout has
  fixed places (`workspace::Layout`: two columns left, two right, one row above, two below); a
  third column needs the layout to hold lists of columns.
- **Shortcut sets.** Shortcuts are editable one by one (Edit > Keyboard Shortcuts: Change, a
  key press, Reset, Reset All; saved in the preferences), but there are no named sets to switch
  between or import from other editors (craft-keymap's `profiles` and `import` could give both).
- **MIDI in / out activity indicators** next to the overload light are drawn but not wired to any
  MIDI device (noted by the person earlier; left alone as asked).
- **A vertical craft slider.** craft-ui has none, so the Graphic EQ's band sliders stay egui
  sliders (`theme::RSlider`); they take no input in a craft container's measuring run.
- **Updating an installed copy** (asked for by the person, 2026-12-04). Running a newer installer
  should be an update, not a fresh install:
  - **Update prompt:** find the installed copy (the `InstallLocation` and `DisplayVersion` the
    installer already writes under `HKCU\...\Uninstall\AudioCraft`) and ask "Update AudioCraft
    0.x to 0.y?"; say so when the installed copy is the same or newer (reinstall / downgrade).
  - **Remember the install folder:** an update goes where the last install went. Today the
    installer always defaults to `%LOCALAPPDATA%\Programs\AudioCraft` unless `--dir` is given, so a
    copy installed elsewhere gets a second copy instead of being updated.
  - **Choose the folder** on a first install (today only through `--dir`), and keep the choice,
    the desktop-shortcut choice and the user's settings across updates.
  - **AudioCraft running:** ask to close it first (its exe cannot be replaced while it runs).
  - **Old files:** remove files the new version no longer ships; replace files atomically so a
    failed update leaves the old version working.
  - Possibly later: AudioCraft itself checking for a newer version (only when the person turns it
    on; nothing is fetched unless asked).
- **Screenshot hooks** for the Command Palette and Help windows (`--shot-dialog` has no name for
  them), so they are checked by tests only.

## Checked only in code, not on real hardware or software

- A hosted plug-in (Replika) heard through the real sound device.
- Docked VST3 / CLAP editors drawing and taking the mouse inside the Plug-ins panel.
- A pro multichannel interface (one device with 8 or more channels) on Windows: Windows' shared
  mode offers only the device's mix format (checked: every device here lists 2 channels), so
  such an interface shows its channels only if Windows' speaker setup gives the device that
  many, or through its separate stereo devices joined in Audio Hardware. An ASIO driver would
  need the ASIO SDK (Steinberg's licence) and is not built in.
- A real AI assistant connecting over MCP.
- The Linux build.

## Checked on this machine (2026-11-27)

- Multichannel outputs: the default output joined by "Voicemeeter In 1" gives 4 outputs; the
  extra device plays its channels (about 30 ms behind the main device) — the ignored test
  `real_extra_output`.
- Multichannel inputs: the default input joined by "Voicemeeter Out A1" records a 4-channel
  take, every channel the same length — `real_extra_input`.
- Real video: a 1280×720 30 fps H.264 MP4 made by the bundled FFmpeg opens and shows its
  pictures in the Video panel; Export Video with Mix writes MP4 (H.264) and MOV files whose
  picture is the original and whose sound is the mix (the test
  `a_video_exports_with_the_mix_as_its_sound` checks size, length and the new sound). A cut
  (from 1 s to 3 s of a 4 s video) comes out 2 s long with the mix as its sound
  (`a_video_exports_a_cut_with_the_mix`).

## Kept on purpose (could be removed later)

- The snap-target panel is an egui popup with craft check boxes: the tool buttons beside it must
  answer while it is open, and a craft menu takes the click that closes it.
- egui windows as carriers (Preferences, Help, Relink Media, effect windows, Track EQ): their
  chrome is AudioCraft's craft header and frame (`cw::window_header`, `cw::window_frame`), the
  window itself is still egui's.

## Fixed in the 0.19.2 review (2026-12-02)

- Crashes where a value was kept in a range whose ends had crossed (`clamp` panics then):
  effects on a file at a low sample rate (De-Esser, Multiband Compressor, Guitar Suite,
  Center Channel Extractor, Scientific Filter), the spectral selection's gain knob in a short
  spectral lane, dragging a Graphic Phase Shifter point between two very close neighbours, and the
  rack's drop line in a tiny rack. They use `audio::fit`, a clamp that never panics.
- The MCP access token's preview cut the text at byte 8 (a panic inside a character).
- Removed: the unused older Effects Rack panel (`effects_rack_simple`), `cmenu`'s classic
  (non-craft) rows with `theme::menu_button` / `check_item` / `radio_item`, and the effect
  category list only that panel used. The `egui::Id::new` sweep and the unused `[patch]`
  entries noted earlier were already done (the build gives no warning for either).

## Fixed in the 2026-11-26 review

- The red-and-white box that flashed when moving between menu-bar menus: egui's "Double use of
  ID" warning. View-menu toggles (`theme::check_toggle`) drew egui buttons inside craft menus,
  which run their rows twice a pass; they are craft check rows now.
- The sound generators' sliders (Generate Speech > Vocal Tract) did not drag: unnamed craft
  slider fields traded identities between a dialog's measuring and drawn runs, so the drag was
  cancelled. Every slider row has a stable id of its own now (`dsp::craft_track`, `cw::slider`).
- The two colour pickers in Preferences (and the track colour) open in a craft popover.
- Preferences, Help, Relink Media, the effect and Track EQ windows, the analysis windows, Save
  Changes and the AI assistant's request get AudioCraft's craft header and frame.
- Track headers' automation pickers ignored the id they were given (two tracks showing "Read"
  shared one picker); each is scoped by its track now.
- Duplicated code: the Keyboard Shortcuts dialog kept a hand-written copy of the shortcuts; it
  lists the keymap now. Unused code removed: four `RSlider` options and its label, five unused
  imports, a needless `mut`.
