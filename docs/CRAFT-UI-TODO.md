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
- [x] Mixer channel strips: menus and pickers on craft (above); their 18-point opener buttons, the
  M / S / R / I toggles, knobs, faders and meters stay AudioCraft's compact drawn controls
- [x] Tracks panel (show/hide buttons, notes; the track rows with their eye toggles stay drawn)
- [x] Track headers in the Multitrack editor: the same as the mixer strips
- [x] Plug-ins panel: the editors' tabs are craft document tabs (close button, middle-click), the
  slot strip's buttons and the messages are craft; the docked editor is the plug-in's own window
- [x] Video panel: a drawn picture with drawn status messages (no controls of its own)

## 4. Window chrome

- [x] Menu bar: a craft MenuBar (mnemonics, keyboard, submenus); every menu's rows, check and
  radio marks, submenus and dividers go through `cmenu`, which draws craft rows while the bar
  draws and the classic ones elsewhere; menus still close 0.6 s after the pointer leaves
- [x] Right-click menus (waveform editor, spectral and pitch rulers, keyframes, Files rows, track
  headers, clips, status bar): craft context menus (`cmenu::context`), rows through `cmenu`
- [x] Drop-down menus: the track headers' input/output/send/envelope buttons, the mixer strips',
  the Effects Rack slot arrows, the workspace bar and the panels' ≡ menus open craft menus
  (`cmenu::dropdown`); the classic combo boxes (Read mode, automation parameter, the editor's file
  switcher, effect presets, plug-in choices, relink picks) are craft pickers (`cmenu::combo`)
- [x] Toolbar: the Waveform / Multitrack switch is craft toggle buttons, the display and tool
  buttons craft icon buttons showing AudioCraft's own icons (`theme::AcGlyph`, a craft glyph), the
  brush size and opacity craft number fields, the workspace tabs craft buttons (the current one in
  the accent outline) with craft ≡ and » menu buttons, Search Help a craft search field
- [x] Transport bar: Stop, Play, Pause, the playhead moves, Rewind / Fast Forward (held), Record,
  Loop and the six zoom buttons are craft icon buttons with AudioCraft's icons (also the Classic
  workspace's Transport and Zoom panels: every `theme::icon_button` is a craft one now); the large
  time readout stays painted (below)
- [x] Panel tabs and panel menus: every docked group's tab row (and the editor's Editor / Mixer
  row) is a craft panel tab strip (`TabStrip`, `TabKind::Panel`: tabs shrink to their first
  letters before they overflow, the rest in its overflow menu), its ≡ a craft icon button opening
  the craft panel menu; moving panels between groups and windows is section 5
- [x] Status bar: its readings are craft text (the transport state and CPU load in the good, warn
  and bad tones); its right-click menu has a craft heading (`cmenu::heading`)
- [x] Keyboard shortcuts through craft-keymap: the shortcuts are a craft-keymap catalog
  (`shortcuts::BINDINGS`, one command per action with each of its chords as a default
  binding); each key press is resolved to a chord on the keyboard's layout and looked up in
  the keymap, and the presses it binds are taken out of egui's input (`shortcuts::take_pressed`)

## 5. Next, once sections 1-4 are done: movable panels (asked for 2026-11-26)

The panels sit where the workspace puts them; they cannot be dragged or popped out yet. craft-ui's
docking (`craft_ui::docking`: `SplitArea`, `DockGroup`, `PanelDrag` drop targets, floating panels
and cross-window docking) is the base, with AudioCraft's workspaces (`workspace.rs`) as the saved
layouts.

- [x] Drag a panel by its tab to another group, or to a group's side to split it: a dragged tab
  carries a `dock::TabDrag`; each group's body is a craft drop target (`GroupTarget`, through
  `drag::zone_target`) whose middle half takes the panel in and whose outer quarters along the
  column or row make it a group of its own there; craft's drag layer paints the preview (the
  group, or the half the panel would take); `App::apply_tab_drop` moves it after the frame
- [x] Reorder the tabs inside a group by dragging: the group's craft tab strip takes a reorder
  rule (`theme::tab_header_ex`), and the finished drag moves the panel in the workspace's group
  (`dock::move_tab`); the strip reports the drop as an `EditEvent::Set`, not a `Commit`
- [x] Pop a panel out into a floating panel over the window (and dock it back by dragging): the
  panel menu's Float Panel, or a tab dragged out of every group and released over the main
  window, floats the panel there (`Layout::floats`, drawn by `App::float_panels` with its own
  tab row); dragging its tab onto a docked group docks it (the emptied float closes), and its
  close button puts its panels back; a tab released outside the main window still gets an OS
  window of its own
- [x] Pop a panel out into its own OS window (a second monitor), and back: a tab dragged out of
  every group and released outside the main window (the strip's tear-off) moves the panel to a window of its own, as the
  panel menu's Undock Panel does; the window's Dock Back, closing it, the panel menu's Dock
  Panel, or dragging its tab onto a main-window group bring it back
- [x] The workspace remembers the new arrangement: each workspace keeps the layout it was left in
  (`Workspaces::edited`, saved with the workspaces), switching back shows it, and Reset puts the
  saved layout back and forgets it
- [x] Keyboard and menu ways to do the same: every panel's ≡ menu (a craft menu, reachable by
  keyboard) has Move Panel To (each other group by its panels), Undock Panel, Undock Panel Group
  and Dock Panel

## 6. The rest (added 2026-11-26, after sections 1-5)

What still drew with egui's own widgets once sections 1-5 were done, found by searching the code for
egui buttons, check boxes, text edits and windows.

- [x] The floating panel's header: a craft caption with the panels' names (drag it, or any empty
  part, to move the float) and a craft close button that docks the panels back
- [x] Menu shortcut labels from the keymap: every menu row, the command palette and Help show
  `shortcuts::for_command`, the keymap's chord when the keymap runs the command (else the command
  list's text), written the keymap's way for the platform (`shortcuts::display`); a test keeps the
  command list's shortcuts and the keymap in step
- [x] A separate panel window's bar: Add Panel and Dock Back are craft buttons (`cmenu::menu_button`
  is a craft button with a chevron), its empty-window note craft text
- [x] Command palette (Ctrl+Shift+P): a craft search field (Enter runs the first match) over
  craft command rows (`cw::command_row`: the title, the keymap's shortcut at the end), in a box
  with a craft caption and close button
- [x] Help: the Search Help results are craft command rows with a craft ⓘ button for the help
  page; the Help window's search is a craft field, its list craft picks, its text craft text
- [x] Relink Media window: craft text, buttons, check boxes, radio buttons and folder field
- [x] Plug-in windows (`plugins.rs`): the generic parameter editor's labels, check boxes and
  sliders are craft ones (`cw::slider`)
- [x] The AI assistant's Allow / Deny window: craft text and buttons
- [x] The voice (vocal tract) panel: craft text, voice picks, sound buttons, the words field
  and the whisper check box
- [x] The remaining labels, check boxes, radio buttons and buttons everywhere (`dialogs`, `dsp`,
  `extras`, `keys`, `lanes`, `menus`, `panels`, `prefs_ui`, `rack`, `ui_multi`, `ui_wave`): they
  call `crate::cw`, craft stand-ins for egui's quick calls (`label`, `text_as` with a craft look,
  `button`, `button_if`, `small_button`, `icon`, `checkbox`, `radio_value`, `selectable`,
  `text_field`, `slider`) written by `tools/_craft_rest.py`; the lane header's Show Envelopes
  is a craft picker, the track-effects panel's Add Effect a craft menu, its row buttons craft
  icon buttons. The multitrack's snap-target panel keeps egui's click-through popup (the tool
  buttons must answer while it is open; a craft menu takes the click that closes it) with craft
  check boxes inside

## 7. Columns and rows (asked for 2026-11-26)

- [x] Dock panels beside each other: a tab dropped on a group's edge across its column (left or
  right in a side column, above or below in a row) makes a column (row) of its own beside it, up
  to two columns a side and two rows under the editor (`dock::insert_line`); along the column it
  still splits the group, in the middle it joins it. When a side already has two, the panel
  stacks in the column instead
- [x] Drop a tab beside another group's tab names: every group's tab row is a drop target too
  (`dock::RowTarget`); the panel joins that group at the gap between the two tabs nearest the
  pointer, an insertion line showing where (the group's own tabs keep reordering as before)
- [x] Drag the border between docked panels: a divider between two groups of a column (a row)
  takes a drag (the resize cursor and an accent line show it) and moves their border, neither
  group going below 56 points (`dock::group_splitters`, `resize_pair`); the workspace keeps the
  sizes. The columns' widths and the rows' heights against the editor already dragged
- [x] Dock against the editor: a band along each edge of the editor (`dock::EditorTarget`) takes a
  dragged tab as a new column on the left or right next to the editor, a row under it, or a group
  in the row above it; craft's drag layer shows the area it will take

## 8. Review fixes (asked for 2026-11-26)

- [x] Menu-bar flash (egui's duplicate-id warning): View menu toggles are craft check rows
- [x] Generate Speech > Vocal Tract sliders drag (stable ids for craft slider fields)
- [x] Preferences' colour pickers in a craft popover; AudioCraft's egui windows get a craft
  header and frame (`cw::window_header`, `cw::window_frame`)
- [x] Per-track automation pickers scoped by track; the Keyboard Shortcuts dialog lists the keymap
- [x] What is still missing: `docs/MISSING.md` (since 2026-12-07 in the open issues list, `ISSUES(N).md`)

## 9. Windows on craft-ui (CraftLibs task 2, 2026-12-13)

- [x] Preferences, Help, Relink Media, the Rack effect windows, the Track EQ and Convert
  Unsupported Files: craft-ui's own window (`craft_ui_panels::dialog::Dialog`, modeless) through
  `cw::tool_window` / `cw::tool_window_footed`, replacing the egui window with a craft header and
  frame; Export Video with Mix's progress is craft's `JobProgress` (`cw::job_progress`)
- [x] The snap-target panel: a craft `Popover` hung from its arrow (a press outside closes it and
  reaches the tool buttons)
- [ ] Still egui windows: Command Palette, Console, the compatibility popup's carrier, the dialog
  carrier in `dialogs.rs`, Amplitude Statistics, Frequency Analysis, separate panel windows,
  Save Changes, the export/mixdown progress, the AI assistant's Allow window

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
- Menu functions shared by the menu bar and a right-click menu (`clipboard_menu`) draw through
  `cmenu` (`item`, `check`, `radio`, `submenu`, `sep`): craft rows inside the bar's craft menus
  (`cmenu::set_active`), classic rows in egui popups. Craft menus count as open (overlay
  `any_open`) through their short closing animation.
- Craft opens a context menu when the right click lands in the opener's `rect`, not its clipped
  interact rect: a Files row wider than its scrolled panel opened its menu over the track headers
  beside it. `cmenu::context` passes the opener clipped to `interact_rect`.
- `AUDIOCRAFT_SHOT_CLICKS="frame:x,y:r"` right-clicks (for photographing context menus).
- A craft tab strip squeezed below its natural height scrolls (a scroll bar shows at its end):
  `theme::tab_header` lets it take its natural height, and the bottom row's stopper
  (`dock::SELECTION_VIEW_MIN_H`) grew from 128 to 142 points to keep Selection/View whole.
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
clock (a readout that scales with the panel); the transport's time readout (click to change the time format); the track headers' and
mixer strips' compact name fields, pan glyph and opener buttons; the colour swatch's picker
(a hue strip and saturation square drawn by `theme::colour_field`); and `cmenu`'s classic
fallback rows (only drawn outside a craft menu).
