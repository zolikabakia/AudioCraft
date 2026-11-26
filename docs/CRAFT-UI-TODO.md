# Moving AudioCraft's interface onto craft-ui: the to-do list

What still draws with classic egui widgets and has to move onto craft-ui (the ArtCraft
guidelines' library), in the order we work through it. Each item is ticked when it is done,
built, tested and photographed. Background and decisions: `docs/CRAFT-LIBS.md` (steps 7-9).

How a dialog moves: `dialogs.rs` shows it inside a bare carrier window (`is_craft_dialog`), and
its body is a craft `DialogFrame` (`craft_form`): the title row, the fields in one shared label
column (`FieldGroup`), and the footer (Cancel + a primary action button). Colours come from
AudioCraft's own theme (`theme::craft_theme`). Escape cancels every craft dialog; Enter in a name
field accepts.

## Done

- [x] Base: craft-ui runtime, the storytold egui fork, craft fonts with symbol fallbacks
- [x] AudioCraft's colours for craft widgets (live theme, every AudioCraft theme)
- [x] Dialog: New Audio File
- [x] Dialog: New Multitrack Session

## 1. Simple form dialogs (done 2026-11-26)

- [x] New Workspace (name)
- [x] Rename Marker
- [x] Rename Track
- [x] Gain
- [x] Normalize
- [x] Match Loudness (the dialog)
- [x] Insert Silence
- [x] Convert Sample Type
- [x] Interpret Sample Rate
- [x] Delete Silence
- [x] Mark Audio
- [x] Pitch Bender
- [x] Click/Pop Eliminator
- [x] File Already Exists (Replace / Don't Replace)
- [x] Message boxes

## 2. Dialogs with previews or lists

- [x] Fade In / Fade Out (curve picture)
- [x] Generate Tones, Generate Noise, Generate DTMF Tones (preview row)
- [x] Stretch and Pitch
- [x] Noise Reduction (noise print)
- [x] Frequency Band Splitter
- [x] Gain Envelope / Fade Envelope
- [x] Sample Rate Mismatch (three choices)
- [x] Track Color (swatches, picker)
- [x] Edit Workspaces (list)
- [x] Generate Speech
- [x] Video Color Space
- [x] Sound Remover (sound model)
- [x] Effect settings: the dialog's frame, footer and Preview; Doppler Shifter
- [x] Each effect's own editor (dsp.rs / fx_ui.rs / equi.rs): craft group boxes (`fx_ui::bank`),
  slider rows with their scale as labelled marks (`dsp::slider`, `scale_slider`), pickers,
  segmented choices, number fields, buttons and notes; the Parametric EQ's band table (scrolls
  sideways for its nine bands). Drawn: knobs, graphs, response views, the graphic EQ's faders
- [x] Export Audio File / Export Multitrack Mixdown
- [x] Batch Processor
- [x] Audio Plug-In Manager
- [x] Keyboard Shortcuts, About
- [x] Session compatibility popup (.sesx): craft form with a radio group, Preview / Save as
  AudioCraft Session, the warning checkbox; Escape cancels (`--shot-dialog compat`)
- [x] Preferences (17 categories): craft search field, category list, title and footer; every page's
  checkboxes, pickers, number and text fields, sliders (name double-click resets), radio group
  (video decoder), buttons and notes. Drawn: the theme previews and the keyframe sample

## 3. Panels

- [x] Effects Rack (Clip Effects / Track Effects): craft Clip/Track switch, preset picker with
  save/delete, labels and values, Mix slider, Apply and Process; the slot rows (drag to
  reorder, power drag), knobs, meters and the AudioCraft-icon toggles stay drawn. Its
  slots' effect menu moves with the menus (section 4). Picture: compare/effects-rack-before-after.png
- [x] Media Browser (up button, drive picker, search field; the folder/file rows stay drawn)
- [x] Files (craft icon toolbar: open, new, insert, close, relink turning into a warning with
  offline media; play/stop, loop and auto-play toggles; the file table with resizable columns,
  multi-select and drag to the timeline stays drawn) and Favorites (full-width craft buttons)
- [x] Markers (add, name fields, Go/remove; times stay AudioCraft's time readouts)
- [x] Properties (craft sections of inspector rows: text, number, select, slider, switch fields)
- [x] Metadata (schema picker, search, craft sections of inspector rows with text fields)
- [x] History (Undo, Redo, New Session; the state rows stay drawn)
- [x] Selection/View (time format picker, labels; the times stay AudioCraft's time readouts)
- [x] Time fields everywhere (Markers, Selection/View, Properties): a craft text field with
  AudioCraft's time codec (`panels::TimeCodec`: every time format, any time typed) and a
  drag layer that scrubs it while it is not being typed in
- [x] Effects Rack slot arrows: outlined when empty, solid when filled, a hover plate (an empty
  slot's arrow fills to say it takes an effect), a pressed plate, the accent while the menu
  is open, dim outlines in the placeholder rack
- [x] Levels, Phase Meter: drawn meters with no controls; they stay AudioCraft's own (see below)
- [x] Essential Sound (type switch, craft sections of checkboxes, sliders, pickers; Clear,
  Cancel, Apply)
- [x] Match Loudness panel (target number field, Run, the measured table in craft text)
- [x] Frequency Analysis (FFT size picker; the plot stays drawn), Phase Analysis (a drawn
  scope), Amplitude Statistics (craft text table), Diagnostics (effect picker, Scan / Repair All /
  Clear, problem times as craft links)
- [ ] Mixer channel strips (faders, knobs and meters stay painted app components)
- [x] Tracks panel (show/hide buttons, notes; the track rows with their eye toggles stay drawn)
- [ ] Track headers in the Multitrack editor
- [ ] Video, Plug-ins panel

## 4. Window chrome

- [ ] Menu bar and menus (craft-menu)
- [ ] Toolbar (Waveform/Multitrack, tools, workspaces bar, Search Help)
- [ ] Transport bar
- [ ] Panel tabs, panel menus (the docking frames)
- [ ] Status bar
- [ ] Keyboard shortcuts through craft-keymap

## Notes

- Number fields in craft dialogs write decimals the way Windows' regional setting does (a comma
  on a Hungarian or German system: "0,5"), as the guidelines' number fields do; the classic
  panels still write a point. They meet once the panels move.
- `--shot-dialog gain|convert|silence|interpret|rename|message` photographs section 1's dialogs.
- `--shot-dialog fade|tone|stretch|noisered|split|envelope|workspaces|about|shortcuts|color`
  photographs section 2's dialogs (`color` needs `--demo --multitrack`).
- A craft form's body runs twice a pass (an invisible, disabled measuring run, then the real
  one): classic egui widgets inside it never act in the measuring run, but anything else with an
  effect (starting a preview, capturing a noise print) is set as a flag in the body and done
  after `craft_form` returns, once.
- The craft time field is taller than the classic readout: the bottom strip's minimum height
  (`dock::SELECTION_VIEW_MIN_H`) went from 116 to 128 so Selection/View keeps both rows.
- A craft `Segmented` never wraps: six choices (the Metadata schemas) overflowed a narrow panel, so
  long choice lists use a content-sized `Select`.
- Craft text wraps at the room it is given, and an egui `Grid` then narrows the column to the
  wrapped width ("Peak / Amplitude"): table cells use `panels::cell_text`, which samples its own
  text so the cell keeps the text's width.
- Icons craft's set lacks are craft glyphs (`craft_ui::primitives::Glyph`), so craft buttons colour
  them like any icon: the Files panel's Auto-play is `panels::AutoPlayGlyph` (a play triangle and a
  pointer: "picking a file plays it").
- A craft slider field with labelled marks measures shorter in a container's measuring run than
  when drawn (the marks count only once drawn): effect slider rows hold a 44-point minimum
  height, or the dialog cuts off its last row. At most five marks are labelled.
- After an interrupted build the incremental cache can fail to link (LNK2019/LNK2001
  `anon.*.llvm.*`): build with `CARGO_INCREMENTAL=0`.
- Avoid egui `Grid`s and `ScrollArea`s with reserved heights inside a craft form: the form's
  measuring run sized an empty grid at zero but the real run gave it a row, which cut off the
  dialog's last row (Batch Processor). Rows of `Field`s measure the same in both runs, and the
  dialog frame scrolls its whole body.
- `--shot-dialog export|doppler|plugins|speech|batch` (and `--fxshot NAME`) photograph part 3.
- Painted surfaces inside craft dialogs stay AudioCraft's own (the fade curve, the envelope's
  curve editor, the colour swatches and picker).

## Stays painted (no craft component; allowed by the guidelines' customisation ladder)

Waveform and spectral editors, the multitrack timeline and clips, keyframe lanes, meters,
knobs, faders, the dB scales: these are AudioCraft's own drawn surfaces, coloured by its theme.
Also the drawn list rows of History, Media Browser and the Effects Rack; the Levels and Phase
meters, the phase scope and the frequency plot; the Time panel's large
clock (a readout that scales with the panel); the Zoom panel's buttons (AudioCraft's own zoom
icons, which craft's icon set has no match for: they move with the toolbar in section 4).
