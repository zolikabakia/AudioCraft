# AudioCraft

**An audio editor and multitrack mixer for Windows, macOS and Linux, written in pure Rust.**

Record, cut and clean up audio in the Waveform editor, build a mix of many tracks in the
Multitrack editor, and finish it with effects, automation and loudness matching. AudioCraft is a
native program (eframe/egui, no web views, no account, no internet needed): it works on your
local files only. It follows the ArtCraft guidelines (a familiar professional layout and
shortcuts, every feature a documented command), is MIT licensed, and was built clean-room from
public knowledge only.

If AudioCraft is useful to you, you can [buy me a coffee](https://buymeacoffee.com/BKSN).

## Highlights

- **Waveform editor:** opens WAV, MP3, FLAC, OGG, M4A and AIFF; cut, copy, paste, crop, fades,
  markers, a spectral view and unlimited undo with a History panel.
- **Multitrack editor:** tracks with volume, pan, mute, solo and record arm; clips you move, trim,
  split, fade and give envelopes; automation lanes, snapping and a mixer.
- **Effects:** EQ, compressor, limiter, noise gate, DeHummer, delay, reverb, chorus, flanger,
  distortion and more, live in the Effects Rack or applied for good; noise reduction,
  time-stretch, pitch shift and loudness matching.
- **Plug-ins:** hosts CLAP and VST3 effects.
- **Video:** opens a video's picture and sound itself (MP4, MOV, MKV, WebM, AVI, MPEG, Ogg), no
  other program needed; a converter handles the few formats it can't read.
- **Scriptable:** every feature is a command ([docs/COMMANDS.md](docs/COMMANDS.md)), runnable
  from menus, shortcuts, batch runs (`--batch`) and an MCP server for AI assistants.
- **Tested:** over 900 automated tests, including undo and redo of every edit.

The full list is under [Features](#features) below.

## Screenshots

Each main view on its own (left) and with the demo project loaded (right).

| | Empty | With a project |
|---|---|---|
| **Waveform editor** | ![The Waveform editor with no file open](docs/images/waveform-empty.png) | ![The Waveform editor with the demo melody open](docs/images/waveform-loaded.png) |
| **Multitrack editor** | ![The Multitrack editor with no session](docs/images/multitrack-empty.png) | ![The Multitrack editor with the demo session: a melody and two beat clips](docs/images/multitrack-loaded.png) |
| **Mixer** | ![The Mixer with no session](docs/images/mixer-empty.png) | ![The Mixer with the demo session's tracks](docs/images/mixer-loaded.png) |
| **Script window** | | ![The Script window docked at the right: a script making every track 3 dB quieter, and its trial run listing the four changes it would make](docs/images/script-window.png) |

They are AudioCraft's own screens, taken with `audiocraft --screenshot out.png [--demo]
[--multitrack | --mixer]` (version 0.32.11; the Script window with `--demo --multitrack
--scriptshot trial`, 1.4.0), and are covered by the project's MIT licence.

## Download

Get the latest build from [Releases](https://github.com/zolikabakia/AudioCraft/releases/latest):

| System | File | How to install |
|---|---|---|
| Windows 10/11 (64-bit) | `AudioCraft-…-setup.exe` | Run it. It installs for your user (no administrator rights), or updates an earlier install in place. |
| macOS (Apple silicon / Intel) | `…-macos-arm64.dmg` / `…-macos-x86_64.dmg` | Open it and drag AudioCraft onto Applications. |
| Linux (x86-64) | `AudioCraft-…-x86_64.AppImage` | Make it executable (`chmod +x`) and run it. |

### ⚠️ Windows and macOS will warn you the first time

The downloads are **not code-signed**. Signing needs a paid certificate (a Windows code-signing
certificate, and Apple's $99-a-year Developer Program for macOS), which this project does not
have yet. The program is the same either way: every release is built by GitHub Actions from the
code in this repository. But without a signature, Windows and macOS can't tell who made it, so
they warn you:

- **Windows** shows a blue box: *"Windows protected your PC. Microsoft Defender SmartScreen
  prevented an unrecognized app from starting"*, with *Publisher: Unknown publisher*.
  Click **More info**, then **Run anyway**.
- **macOS** says *"AudioCraft" Not Opened: Apple could not verify "AudioCraft" is free of malware*
  (older macOS: *can't be opened because Apple cannot check it for malicious software*).
  Click **Done**, open **System Settings > Privacy & Security**, scroll down and click
  **Open Anyway** next to AudioCraft, then confirm. You only do this once.
  If macOS says the app *"is damaged and can't be opened"*, run this in Terminal, then open it again:
  `xattr -dr com.apple.quarantine /Applications/AudioCraft.app`
- **Linux** shows no warning.

## Features

- **Waveform editor:** open WAV/MP3/FLAC/OGG/M4A/AIFF, save WAV (8/16/24/32-bit, 32-bit float); cut,
  copy, paste, mix paste, crop, delete and insert silence; unlimited undo with a History panel; markers;
  zoom and scroll; drag-in fade handles with curve control; HUD gain knob; spectral frequency display.
- **Effects:** amplify, 6-band parametric EQ, filters, compressor, hard limiter, noise gate, DeHummer,
  delay, reverb, chorus, flanger, distortion and stereo expander. Effects can run live in the Effects
  Rack (per file or per track) or be applied permanently; its ten slots and Input/Output/Mix strip stay
  visible even before a file is opened. There is also noise reduction from a noise
  print, normalize, fades, match loudness, time-stretch (keeps pitch), pitch shift (keeps length),
  varispeed, tone and noise generators, and favorites.
- **Multitrack:** tracks with volume, pan, mute, solo, record arm, a live effects rack and a level
  meter; clips that can be moved, trimmed, slipped, split (razor), faded and given volume envelopes
  (a trimmable clip edge shows a bracket enclosing the clip, "[" left and "]" right; at a seam
  between touching clips the clip the pointer is in takes the edge; the track headers' width is
  dragged at their right end, over the meters, so a clip at zero keeps its left edge);
  with the **Move tool** (the black mouse) Shift+click on a clip selects every clip in its row and
  Ctrl+click toggles the one clip; on empty lane space Shift+click selects every empty span of the
  row and Ctrl+click toggles the span clicked; over a clip's top bar these clicks work with every
  tool (the one grab zone they all share). The whole selection is highlighted, not just the clip
  picked last. Holding Shift while dragging locks the move to the main 8 directions (a mostly-upward
  drag moves the clip straight up, a mostly-rightward one straight along its track);
  track and Master **automation lanes**: the chevron beside each Read selector opens a lane *under*
  the track (the track grows), with Show Envelopes (Volume, Pan), Select (which one is edited), and
  protect / clear / previous / add / next keyframe tools; drag the lane's lower border to resize it; the wheel scrolls the tracks, and over the track headers or with Alt held it makes every track taller or shorter (scrolling is a view change and is never logged in the undo history);
  snapping (its magnet is in the Multitrack Tools corner, together with the other
  modifiers; the small arrow beside the magnet opens a regular drop-down menu of targets: clip
  starts and ends, markers, the ruler's time marks, the playhead and the session start; moved clips and trimmed or
  stretched clip edges snap to the other clips' starts and ends on their own track and on the
  tracks above and below, and stay snapped while the drag rests there); the time
  display format (decimal, samples, seconds, SMPTE, CD) is picked at the top of the Selection/View
  panel (the bottom row can't be dragged smaller than that panel needs); a **pre-render gauge**
  along the ruler's top edge, in the theme's colours, whenever a track has Pre-render on (the
  lightning button in Track Effects): filled where the tracks already play from rendered audio,
  faded over the stretch still being rendered (renders run a little every frame; outside the
  rendered stretch a track plays its effects live; hover for the percentage and cache use).
  Pre-render is dynamic (Preferences > Multitrack > Pre-render): pre-rendered tracks share a
  cache cap in MB; when a track's whole render fits its share the whole session is filled,
  otherwise the render follows the playhead, a set number of seconds ahead and behind, dropping
  what falls behind and starting over where the playhead jumps. Each render carries on past
  the track's last clip until its effects have died away (a reverb or delay tail), up to the
  "longest effect tail" setting; a mixer view; session save/load (`.acsession`);
  **library-based media links**: sessions (.acsession and .sesx) store every media file relative
  to the session file (with `../` steps when it sits higher up), so moving or copying the whole
  library folder (the deepest folder holding the session and all its media) anywhere keeps
  every link; the old absolute path is only a fallback. Media that can't be found stays in the
  session as an *Offline* file (silent, its clips kept, its link saved) and **Relink Media**
  (File menu, or the link button in the Files panel) opens: search a folder only or it and every
  folder inside it, ignore case, accept any audio extension, require the file to be long enough
  for its clips, pick among several matches, or locate a file by hand;
  mixdown to a file or to a new file.
- **Preferences that act:** Auto Save writes `name_backup_time.acsession` copies of a changed
  session into a Backups folder beside it every few minutes, keeping the newest few (audio never
  saved is left out of a backup); Data: triangular dither when WAV/AIFF/FLAC is written at 8, 16
  or 24 bits, clipping 32-bit float files above 0 dBFS on open, and a short crossfade at delete
  and cut seams in the Waveform editor; Effects: the default mix of a newly added effect and the
  start-up plug-in scan; Memory: the session history limit; General: how the view follows
  playback (page, centred, off) and opening the last session on start-up; Multitrack: new
  tracks' lane height and Pre-render; Multitrack Clips: automatic crossfades on or off. Media & Disk
  Cache keeps opened files' waveform peaks in a media cache in the temporary folder, as craft-libs
  peak files that are used only while the file is unchanged (oldest go past the cache limit), and the temporary folder also holds exports in progress and speech
  takes; Multitrack Clips: the default crossfade curve (equal power, linear, logarithmic),
  smooth (never overshooting) curves through fade points, and "play overlapped portions" (off: a
  clip under a later one is silent there, unless the two are crossfaded); Playback and
  Recording: Play with Pre-roll and Post-roll (Ctrl+Shift+Space), punch-in recording on the
  time selection, and Multitrack playback stopping after the last clip once the sound has died
  away. Each Preferences page says at the top which of its settings are not connected yet
  (now only the control-surface device and parallel effects).
- **Scripts (Luau) and the Script window:** a script does a whole edit in one go (loops and
  conditions over tracks, clips, groups, markers, automation and effects, in seconds and dB;
  `docs/SCRIPTING.md`, with "Your first script" for people who have never programmed). Window >
  Script opens a dockable editor (colours, line numbers, indent on Enter, find, its own undo) with
  Run (Ctrl+Enter), Trial Run (Ctrl+Shift+Enter, changes nothing and lists what would change),
  Stop, ready examples and the API page. A run is one undo step named after the script; an error
  marks its line. Saved scripts are `.luau` files in a Scripts folder beside the settings, listed
  in the window and under Multitrack > Scripts (a click runs one). Unsaved text survives closing
  and restarting. An AI assistant shares the window over MCP (`get_script`, `write_script`,
  `run_script`): you watch it write (its lines marked), it never writes over your typing (its
  version waits beside yours: Take It / Keep Mine), and its text shows hidden characters visibly.
  Scripts never reach files, the network, other programs, saving or the transport, never hold up
  the window long and never touch the audio.
- **Track groups:** pick tracks and choose Group Tracks (Ctrl+Shift+G; the track header's menu
  or Multitrack > Track). A group is a folder with its own header row: its name (typed in place),
  colour, the number of its tracks, and a fold arrow that folds its tracks into that one row,
  which then shows their clips small (Alt+click folds or opens every group; folding is saved with
  the session but is no undo step). The group's Mute and Solo act on all its tracks, which keep
  their own buttons (dimmed while the group decides). Drag tracks into or out of a group by their
  colour strip (the drop line is set in and in the group's colour when it lands inside), and drag
  the header's strip to move the whole group. Nothing is changed out of sight: a folded or hidden
  track is skipped by drags, drops and Insert, and Paste or a track command on it says why it does
  nothing. Ungroup keeps the tracks; Delete Group asks whether
  they go too. A group never changes the sound by itself; a .sesx save writes the tracks
  ungrouped with the group's mute and solo on them.
- **Bus tracks:** Multitrack > Track > Add Stereo Bus Track. A track's send (Sends header
  view: on, level, pre/post fader) or its whole output (output menu > Bus) can feed a bus, and a
  bus can feed another bus (Drums → Drum Group → Mix Bus; never in a loop). Busses are mixed
  after the tracks that feed them, through their own effects and fader, into the Master; they
  stay audible while a feeding track is soloed, and a soloed bus keeps every track that feeds
  it (through other busses too) playing. Routes are kept by the bus's id, so
  renaming a bus keeps them. Busses, track outputs (a bus, the Master, a hardware output or
  None) and sends (bus, level, pre/post fader, on or off) are kept in `.acsession` files and in
  `.sesx` saves, as is the volume and pan automation of the tracks and the Master.
- **Start-up:** AudioCraft no longer loads every VST3/CLAP plug-in when it opens: the list from
  the last scan is shown and each plug-in loads when first used, so opening and closing stay
  fast; the input device's channel count is asked on a background thread. A file opened from
  outside (double-click, "Open with") while AudioCraft runs goes to the open window, which
  comes to the front, instead of starting a second AudioCraft (Windows and Linux; on macOS
  AudioCraft takes Finder's open-files event, but Finder does not offer it for files until that
  has been tried on a Mac).
- **Inputs and outputs:** each track records from any input of the interface, a stereo pair
  ("Stereo In 3/4") or one input ("Mono In 5"), and each armed track gets a take of its own
  input; monitoring uses the same input. Tracks play through the Master, or straight to an
  output pair of their own (output menu > Hardware output > "Out 3/4"; live playback only,
  mixdowns and exports keep every track), or "None". The Master plays on the outputs chosen in
  Preferences > Audio Channel Mapping, which also shows how many channels the devices have.
- **MCP (AI assistants):** Preferences > Control Surface > MCP lets assistants that speak the
  Model Context Protocol work in AudioCraft. Off by default. The running app serves
  `http://127.0.0.1:PORT/mcp` (this computer only, with a secret access token; requests from a web
  page's origin are refused); assistants that start a program use `audiocraft --mcp-stdio`
  ("Copy assistant setup" gives the settings).
  - Tools to look: get_state, list_tracks (with each track's output, send and automation), list_commands, list_effects, get_effects (every knob of a rack's effects), get_automation (a track's, the Master's or a clip's envelopes, and every parameter that can get one), get_changes.
  - Tools to act: run_command, set_playhead, set_selection, set_track, add_track, add_bus, remove_track, set_routing (output and send), add_clip, move_clip, set_clip (also its stretch), remove_clip, add_marker, add_effect, set_effect (turn a knob, switch an effect on or off, set its mix), move_effect (its automation moves with it), remove_effect, set_automation (draw volume, pan, mute, rack, Track EQ or effect-knob envelopes, a clip's volume and pan, and the points that shape its fades, with linear, hold or Bezier curves and their handles), set_curve (one keyframe's curve and handles).

  **Working beside you, live:** an assistant works in the same project while you do.
  - `get_changes` lists every change, numbered, and says whose it was ("you" or "assistant"), so the assistant sees what you did since it last looked.
  - Its edits appear at once, named "Assistant: …" in History and in the status bar. "AI working" shows there while it is active. Ctrl+Z takes its steps back like yours.
  - An edit that arrives while you drag something waits until you let go (at most 5 s).

  Guardrails: four permission levels (Read
  only, Navigate & play, Edit, Full), "Ask me before each change" (Allow / Deny in the app,
  declined after a minute), a requests-per-minute limit, an activity log, every edit undoable;
  quitting, anything that opens a dialog or another program, plug-in scans and choosing where
  files are saved are never available. Protocol: MCP 2025-11-25 (also 2025-06-18, 2025-03-26 and
  2024-11-05); `initialize` gives an `Mcp-Session-Id` that later requests send back with the
  `MCP-Protocol-Version` header (unknown session: 404, unknown version: 400, DELETE ends a
  session; batches only for 2025-03-26 and older). Tools carry titles and read-only /
  destructive / idempotent hints; get_state, list_tracks and list_commands also return
  `structuredContent` matching their `outputSchema`. The stdio bridge re-reads the preferences
  for each message, so turning MCP on or changing the port needs no assistant restart.
- **Keyframes:** every envelope's keyframes (clip volume and pan, track and Master lanes, fade
  points) are small squares that light up under the pointer, select on click (Shift/Ctrl adds) in
  the selection colour, drag (together when several are selected; Shift locks the move to the main
  8 directions) and go away with Delete or a double-click. Click a line to add one. The **Direct
  Selection tool** (white arrow, `A`) shows the
  curve handles: drag a handle to bend the curve (its partner turns with it), Alt+drag a handle to
  move it alone, Alt+drag a keyframe to pull out new symmetric handles, Alt+click a keyframe to give
  it handles or take them away. Sizes and the selection colour are in Preferences > Multitrack.
- **Fades and crossfades** can be shaped: click a fade or crossfade line to add a point, drag it,
  double-click to take it out; the curve runs smoothly through the points and plays as drawn.
- **Audition compatibility:** saving a `.sesx` checks for things the format cannot hold (curved
  keyframes, shaped fades) and offers to convert them (they become ordinary keyframes, so the
  session sounds the same in Audition), save without them, preview the conversion first (one Undo
  takes it back), or save an `.acsession` that keeps everything. The message can be turned off in
  Preferences > Multitrack.
- **Preferences** (Edit > Preferences, `Ctrl+Shift+K`): General, Appearance, Audio Channel Mapping,
  Audio Hardware, Auto Save, Control Surface, Data, Effects, Markers & Metadata, Media & Disk Cache,
  Memory, Multitrack, Multitrack Clips, Playback and Recording, Spectral Displays, Time Display and
  Video, with a search field; saved to `preferences.json` beside the workspaces. Appearance offers
  24 colour themes (AudioCraft, the darker Audition Dark, and the PhotoCraft and VectorCraft
  themes), and Multitrack sets the height of a fresh track's Input and Output buttons. Themes are picked from preview cards (dark and light rows, as in PhotoCraft). Every
  change shows at once while the window is open; OK keeps it, Cancel or Esc puts the old settings
  back (the interface size applies when the mouse button is let go).
- **More of the original's menus:** Edit > Set Current Clipboard (five clipboards), Multitrack >
  Metronome (enable, beats per bar, tempo), Clip > Clip Gain, Bring to Front and Remove Fade In/Out.
  The Effects Rack has sixteen slots. Preferences > Video > Preview resolution picks Fit to panel,
  720p, 1080p or Native for the video picture.
- **Tracks panel:** shows which tracks the Editor displays. The eye at the left of each row
  hides or shows a track (hidden tracks still play); Show All, Hide All, Only Selected and Hide
  Empty are buttons there and in Multitrack > Track Visibility.
- **Speech:** the system voice speaks through the Windows SAPI engine with every installed
  voice (classic and OneCore). Ready voices pick a different real voice each (Woman, Woman 2,
  Man, ...); Pitch uses the engine's own pitch control (about ±4.5 semitones, the voice keeps its
  character). Preview plays on the separate preview player (like the Files panel): the playhead
  and tracks don't move, and the button turns back to Play when the speech ends. The Vocal Tract
  (Pink Trombone model) runs at its tuned 48 kHz with the tongue shaped as in the model, so vowels
  have their own resonances; it has ready voices, Voice size (formants), Whisper, English
  spelling rules and a rising pitch for questions.
- **Sliders:** double-click a slider or its name to put its default value back.
- **Appearance:** Brightness lightens or darkens every surface; Saturation makes all colours
  (track colours included) more vivid or greyer.
- **Drag toggles:** press an effect's power switch, a Tracks panel eye or a track's minimise
  button and drag across the others: they all take the new state of the first one.
- **Spectral displays:** the Spectral Frequency Display has a linear or logarithmic scale
  (right-click its scale), wheel zoom around the pointer, drag to scroll, right-drag to zoom to a
  range; a moved spectral selection keeps its height on screen (or its Hz width: Preferences >
  Spectral Displays). The Spectral Pitch Display is its own pane with note names on the scale, the
  harmonics in red-to-gold and the detected pitch as a blue line; drag the borders between the
  waveform and the displays to share the editor between them.
- **Files panel:** play the selected file, loop it, or auto-play files as you pick them.
- **Recording** from any input device, into a file or onto armed tracks.
- **Analysis:** level meters, amplitude statistics, frequency analysis, and a CSV analysis report
  (peak, RMS and loudness estimate) for the current file.
- **Essential Sound:** one-click loudness, repair (noise, rumble, hum), clarity, width and reverb.
- **Workflows:** marker navigation and CSV import/export; play-selection and return-to-start transport
  commands; Gain and Repair Clipped Peaks; clip duplicate/fade/crossfade and split-at-markers; track
  duplicate/rename/mute-all and clear-solos; spectral attenuate and select-all; and a **Batch Processor**
  that applies a preset to many files and writes them into an output folder.
- **Open and Import:** the file picker leads with **Session and AudioCraft files**
  (`.sesx`, `.acsession`, `.audiocraft`), followed by audio files and All files. Dragging a session
  opens it as a session; dragging a video always goes to the Video panel, never onto an audio lane.
- **Video:** **File > Import Video File...** (`Ctrl+Shift+I`) or drag/drop opens MP4/MOV/MKV/AVI/WEBM
  and other common containers. Import **streams**: the clip's size shows in a few hundredths of a
  second, its sound is decoded while preview thumbnails arrive in batches (long clips decode key
  frames only), and no temporary files are written. When the playhead stops, the exact frame
  under it is decoded at a sharper size. Everything is read by AudioCraft itself, through
  **CraftLibs** (`craft-media` containers: MP4/MOV/3GP, Matroska/WebM, AVI, MPEG-TS/PS, Ogg;
  `craft-video` pictures: H.264, HEVC, VP8, VP9, AV1, MPEG-1/2, ProRes, DNxHD/HR, Motion JPEG, FFV1,
  Theora; `craft-audio` sound: AAC, MP3, MP2, AC-3/E-AC-3, Opus, Vorbis, FLAC, ALAC, PCM): no
  FFmpeg is bundled or run. A picture that is not
  standard Rec.709 8-bit (HDR, BT.2020, 10-bit) brings up a **Video Color Space** window that can
  convert the preview to Rec.709. The file is labelled as video (with its real
  container in the status bar), never presented as a WAV. MP3 and AAC exports are written with
  CraftLibs' encoders too.
- **Convert Unsupported Files** (File menu, or Preferences > Video): the few formats CraftLibs
  can't read (WMV, WMA, ASF, FLV, AMR, RealMedia, Monkey's Audio, WavPack, Musepack; DivX/Xvid,
  WMV or H.263 pictures; DTS or AMR sound) are converted once into formats AudioCraft reads: sound
  to FLAC or WAV, video to MP4 (H.264 + AAC) or its sound alone. Opening such a file opens the
  converter with it on the list. It uses an **FFmpeg you get on request**: **Download FFmpeg**
  fetches a pinned official build (Windows: gyan.dev 9.1 essentials; Linux: John Van Sickle 6.0.1
  static; both GPL-3.0) over HTTPS, shows its size, source and licence first, checks it against
  its SHA-256 before anything in it runs, and keeps it in AudioCraft's own data folder (**Remove
  Downloaded Copy** deletes it); or **Use My Own** picks an `ffmpeg` already on the computer
  (macOS: `brew install ffmpeg`). The internet is used only for this optional download. The
  originals are never changed: copies go beside them or into a chosen folder, with a number added
  to a taken name (or skipped). This window is the only place FFmpeg is ever run.

  ![The Convert Unsupported Files window, asking about a WMA file](docs/images/converter.png)
- **Recording like a tape machine:** arm a track (R) and pick its input, press **Record** (it
  blinks: ready), then **Play** starts recording; Record while playing punches in. Nothing records
  without a session and an armed track (Multitrack) or an open file (Waveform; Record offers a new
  file). Armed and monitored (I) tracks show their input on their meters and in Levels before and
  during recording; **I** plays the input through the output. The take is drawn live, growing on
  every armed track (and in the Waveform editor), while it records. The status bar shows how long
  the free memory lets the take go on; AudioCraft warns at 5 minutes left and stops and keeps the
  take before the memory runs out (a take too large to open is saved to the recordings folder).
- **Generate > Speech** has two tabs: **System Voice** (Windows voices, espeak/flite elsewhere) and
  **Vocal Tract**, a physical voice model (glottis, tract and nose) with tongue/constriction pads,
  pitch, tenseness, vibrato and a "Say" line. Preview plays without adding a file; **Add as New
  File** keeps the window open; speaking runs on a worker.
- **Windows of panels:** Window > **New Window** opens a window for panels (Add Panel menu); a
  panel's menu has **Undock Panel / Undock Panel Group**; closing such a window docks its panels
  back. The **Maximum Editing (Dual Monitor)** workspace puts the panels in a second window for the
  other monitor.
- **Search Help** (toolbar): results drop down while typing; pick one to run it or press ? for its
  help; the Help window lists every command with its shortcut and description.
- **Batch Processor** runs on a worker with a per-file status (Waiting / Processing / Done /
  Error), accepts dropped files and "Add Open Files", and writes into Documents/AudioCraft/Batch by
  default (Open Output Folder shows it).
- **Files panel** columns resize by dragging the header dividers (double-click the Name divider to
  fit the names); the list scrolls sideways when wider than the panel; hover a file for its path.
- **Waveform fade handles** stay where they are let go and can be dragged again (one undo step
  holds both fades); dragged far they stay at the edge instead of vanishing.
- **Effects Rack** holds up to 64 effects: it always shows ten slots and grows past them, keeping
  one empty slot ready for the next effect.
- **Time Display** (View > Time Display, or click the big time): Decimal, Samples, Seconds, SMPTE
  timecode (Preferences > Time Display sets the frames per second) and Compact Disc (75 fps).
  View > Status Bar picks what the status bar shows. Multitrack > Track > Move Track Up/Down,
  Clip > Match Clip Loudness (every clip on the selected track to the same heard level),
  Help > Open Settings Folder.
- **One look for every control:** square-cornered, rectangular panels, buttons, menus and
  dialogs; dark popup menus with a quiet grey highlight (no blue blocks), check marks and radio
  dots in a left gutter; solid blue when on, green power switches, the default dialog button blue.
  View > Next Colour Theme steps through the colour themes; the
  application keeps its AudioCraft name. Each dialog sizes to its own content (they no longer
  stretch to the window's full size).

## Starting a project

With an empty project, the **Waveform** and **Multitrack** buttons open the New Audio File and
New Multitrack Session dialogs; once a file or session exists they simply switch views. Opening
the **Mixer** (tab, panel or command) with no session instantly creates a ready six-track session.

## Commands

Every action has an ID (see [docs/COMMANDS.md](docs/COMMANDS.md)). You can run it from:

- the menus (spectral displays in **View**, analysis panels in **Window** or **Effects**) and the keyboard shortcuts,
- the **Command Palette** (`Ctrl+Shift+P`),
- the command line:

```
audiocraft --list-commands
audiocraft --batch in.wav --do process.normalize=-1 --do favorite.podcast_voice --out out.wav
audiocraft --help
```

`--batch` always writes WAV, so `--out` must name a `.wav` file (anything else is refused).

The Batch Processor (`File > Batch Processor...`) runs the same presets across a list of files
from the UI, writing `name_suffix.wav` into a chosen output folder; one bad file does not stop the rest.

For checking the effect editors, `--screenshot` can open one panel by name:
`audiocraft --screenshot out.png --fxshot "Single-band Compressor"`. The creation and close prompts
can be checked with `--shot-dialog file`, `session`, or `close` (use `--demo` for a populated close
prompt). Add `--autoshot`
to a `--demo --multitrack` screenshot to open the volume automation lanes with example points.
`AUDIOCRAFT_SHOT_PLUGIN=Name audiocraft --screenshot out.png --demo` opens that installed
VST3/CLAP effect in the Plug-ins panel and also saves `out-native.png`, a capture of the window
with its child windows (plug-ins that draw with the GPU may not appear in it).

## Plug-ins panel

**Window > Plug-ins** shows or hides the Plug-ins panel (it docks in its own column at the right
edge). VST3 and CLAP effects open *their own* editor windows there instead of the generic
sliders: insert one in the Effects Rack, or click one that is already there. Each open editor has
a tab (× or a middle-click closes it); the strip under the tabs bypasses the effect, shows which
rack and slot it is in, and offers **Pop Out** (the editor moves into its own floating window and
keeps its tab; **Dock in Panel** brings it back) and **Generic Controls** (the slider window). The
column widens to fit a new editor, the editor scrolls when the column is narrower, and it steps
aside while a menu or dialog covers it. The panel's ≡ menu has **Close All Plug-in Windows**,
**Dock Plug-in Windows in the Panel (on/off)**, the **Audio Plug-In Manager**, and **Close
Plug-ins Panel** (as does the generic **Close Panel**). Closing the panel only hides it: the
editors stay open and come back with it. Docking is a Windows feature; elsewhere (or with
Preferences > Effects > *Open VST3 and CLAP plug-in windows in the Plug-ins panel* turned off)
editors float in their own windows and the panel lists them. CLAP plug-ins that only offer a
floating window keep it.

A plug-in's window drives the very instance that is playing, so turning its knobs changes the
sound at once, also during playback (only a bypassed effect, or one in a rack that is not
playing now, opens on a separate copy whose settings are copied over). After an editor opens,
or when you click back into AudioCraft, the keyboard returns to AudioCraft; Space plays and
stops even while a plug-in window has the keyboard.

Plug-ins are created and switched on by the interface thread (some stay silent when the audio
thread does it), prepared once for stereo, and kept running: a turned knob, a newly saved state,
or another effect being added or bypassed updates the running instance instead of rebuilding it,
so edits are heard while playing. `audiocraft --probe-plugin Name` runs an installed effect the
way playback does and prints its levels before and after a live edit (a diagnostic).

## Build and test

```
cargo build
cargo test --target-dir ../AudioCraft-build/alt -- --test-threads=1
```

Besides unit tests, `src/tests_app.rs` drives the whole app frame by frame (no window, sound card,
native dialog or plug-in): every command with nothing open, with a file, in a session and on odd
audio (empty, one sample, eight channels, NaN samples); every workspace and panel at three window
sizes; clicks across the whole window; and every effect and process on reversed or out-of-range
selections. Tests keep their settings in a temporary folder, never the person's own.
`AUDIOCRAFT_SHOT_CLICKS="frame:x,y;frame:x,y:h"` makes a `--screenshot` run click (or `:h` hover)
at those points (in interface points, i.e. pixels divided by the display scale), e.g. to capture
an open menu.

## Linux build

The same source builds on Linux (x86_64). Tested on Fedora 44; Debian/Ubuntu, Arch and openSUSE
are handled as well:

```
bash scripts/build-linux.sh
```

What the build needs:

- Rust 1.95 or newer. Fedora's own `rust` package (1.100 on Fedora 44) is new enough; elsewhere use rustup.
- A C compiler, pkg-config and the ALSA development package (`alsa-lib-devel` on Fedora).
- Everything else comes from this folder (`vendor/`), so the build needs no network. Copy the whole folder, `vendor/` and `.cargo/` included.

The script checks these first and says what is missing. It installs the packages (the window
system, OpenGL and keyboard libraries are loaded when AudioCraft starts, so their runtime
packages are enough), then builds with `cargo build --release --locked --offline`. It leaves a
ready-to-run copy at `target/dist/audiocraft-linux-x86_64` plus a `target/dist/audiocraft-linux-x86_64.tar.gz`
archive.

- Pass `--no-deps` when the packages are already installed.
- Set `CARGO_TARGET_DIR` to keep a Linux build apart from a Windows one in the same folder.
- `python scripts/check-case.py` finds file names the code writes in another letter case. Windows does not mind; Linux does. On Linux the status bar reads free disk space, RAM and CPU time from the system and `/proc`. Files dragged in from a file manager need X11: under a Wayland desktop AudioCraft opens through XWayland so drag and drop works (`AUDIOCRAFT_WAYLAND=1` runs it as a native Wayland window, which cannot receive files dragged in).

### From Windows (no Linux machine needed)

```
rustup target add x86_64-unknown-linux-gnu
python -m pip install --user ziglang
cargo install cargo-zigbuild
python scripts/build-linux-cross.py
```

This cross-builds the same Linux program into `target/dist/linux/` (program, icon, desktop entry, README,
licence and `audiocraft-linux-x86_64.tar.gz`). Zig links it against glibc 2.28, so it runs on
Linux desktops from 2018 on (Ubuntu 20.04+, Debian 10+, Fedora 29+). It needs only the ALSA
sound library (`libasound.so.2`, on every desktop install) and loads X11/Wayland/OpenGL when it
starts. For the link step the script builds a stand-in for ALSA that is never shipped. Unpack
with `tar xzf audiocraft-linux-x86_64.tar.gz` and run `./audiocraft-linux-x86_64/audiocraft-linux-x86_64`.
Generate Speech uses `espeak` or `flite` from the distribution's packages.

**The icon on Linux.** The window carries the app id `audiocraft` (Wayland's app id and X11's
window class) and the AudioCraft icon. Desktops take the icon from the app menu's entry, so
the package also has the desktop entry and the icon in the icon theme's sizes (16 to 512 px,
`icons/hicolor/<n>x<n>/apps/audiocraft.png`). `sh audiocraft-linux-x86_64/install.sh` installs
them for you alone, with no root needed: the program in `~/.local/bin/audiocraft`, the icons in
`~/.local/share/icons/hicolor`, the entry in `~/.local/share/applications`. AudioCraft then shows
in the app menu, the taskbar and the dock with its icon. `uninstall.sh` takes all of it away again.

**Offline builds.** `.cargo/config.toml` points Cargo at `vendor/crates` (every crates.io and git
dependency, made with `cargo vendor --locked vendor/crates`), so the program builds without the
internet: `cargo build --offline`.

For a binary without installing anything locally, push this folder to GitHub: the
`Linux build` workflow (`build-linux.yml`) compiles it on Ubuntu and uploads
`audiocraft-linux-x86_64` as a downloadable build artifact. The `--screenshot out.png` check works
on Linux as well; its window opens unfocused and is not lowered there.

Tests never touch the plug-ins installed on your machine. Environment switches:

- `AUDIOCRAFT_NO_PLUGIN_SCAN=1`: don't scan or load CLAP/VST3 plug-ins.
- `AUDIOCRAFT_PLUGIN_PATH`: scan only these folders (separated like `PATH`) instead of the standard CLAP and VST3 folders.

## Reused open-source code

`vendor/` holds three crates from **SoundCraft** (ArtCraft, MIT OR Apache-2.0; see
`vendor/SOUNDCRAFT-LICENSE-MIT`, `vendor/SOUNDCRAFT-LICENSE-APACHE`, `vendor/SOUNDCRAFT-NOTICE`
and `vendor/SOUNDCRAFT-ATTRIBUTION.md`): `soundcraft-dsp` (built-in effects),
`soundcraft-clap-host` and `soundcraft-vst3-host` (third-party plug-in hosting). AudioCraft
changed them to add `set_search_paths` (injectable plug-in folders), and in `soundcraft-dsp`
removed the modules it never used (pan, offline, meter, spectrum, pitch detection), takes the
biquad filter designs from craft-audio-dsp, and removed the 21 effects that open as craft-libs
effects (19 in 0.35.0, the Ring Modulator and Bit Crusher in 1.5.0; what stays: the Channel Strip
with its EQ and dynamics, Auto Pan, Rectifier, Subharmonic, Time Shift, DC Offset Removal and the
three instruments; see `docs/CRAFT-LIBS.md`). No FFmpeg is bundled.

The Vocal Tract speech model (`src/tract.rs`) is AudioCraft's own implementation of the published
physical model popularised by **Pink Trombone** by Neil Thapen (MIT licence): an LF glottal source
(Fant, Liljencrants and Lin, shaped by Rd) driving a Kelly-Lochbaum waveguide tract with a nasal
branch. Credit for the model and its parameter choices goes to that work; no code was copied.
An FFmpeg downloaded by Convert Unsupported Files comes from its publisher (gyan.dev on Windows,
John Van Sickle on Linux) under FFmpeg's GPL-3.0 licence; it is a separate program kept in
AudioCraft's data folder, never bundled with or linked into AudioCraft.

## Installers

| System  | File                                          | How to make it                                           |
|---------|-----------------------------------------------|----------------------------------------------------------|
| Windows | `target/dist/windows/AudioCraft-<version>-setup.exe` | `python scripts/build-windows-installer.py` (on Windows) |
| Linux   | `target/dist/AudioCraft-<version>-x86_64.AppImage`   | `bash scripts/build-appimage.sh` (on Linux)              |

**Windows.** The setup program (its source is in `installer/`) carries AudioCraft and the
licences, compressed.

- It installs for your user only, so no administrator rights are needed, into `%LOCALAPPDATA%\Programs\AudioCraft`
  or a folder you choose.
- It adds a Start menu entry and a desktop shortcut.
- Run where AudioCraft is installed already, it updates that copy where it is (it asks first, and
  says so when the same or a newer version is there). It asks you to close AudioCraft if it is
  open, keeps your desktop shortcut choice, and replaces the files only once all of them are
  written, so a failed update leaves the old version working.
- It lists AudioCraft under Settings > Apps, where Uninstall removes it again.
- Your settings and audio files stay when you uninstall.
- `--quiet` installs without questions, and `--dir PATH` installs elsewhere.

**Linux.** The AppImage is one file: make it runnable (`chmod +x`), then start it.

- It needs a desktop's usual window, OpenGL and sound libraries. If one is missing, AudioCraft names it and prints the install command.
- On a system without FUSE, run it with `APPIMAGE_EXTRACT_AND_RUN=1`.
- `bash scripts/build-linux.sh` also makes a plain program and a `.tar.gz`.

A Mac `.dmg` needs a Mac with Apple's tools and is not made here.

**Speed on each system.** `audiocraft --bench OUT` times every effect and the offline work.
`python scripts/compare-bench.py` puts two such runs side by side; see
`docs/PERFORMANCE-WINDOWS-LINUX.md` for Windows against Linux on one computer.

**Stress test.** `audiocraft --stress OUT` runs, with no sound card, what the unit tests only
touch: 64 microphones at 192 kHz in 32-bit float through the recording path (simulated devices
at the smallest buffers, a coded signal on every channel so any sample out of place is found,
each callback timed against its deadline and checked for allocations), a stalled interface, a
missing pool helper, several devices on their own clocks, long takes (memory per minute, the
copy at Stop, how long this computer can record) and saving them (WAV past 4 GB as RF64, FLAC
24-bit and the others) read back bit-exact; every built-in effect's cost, a 64-track 192 kHz
session with ten effects a track, every automatable setting moved each block and in jumps
(NaN, denormals, clicks, an effect's state kept across a change), and the effect rebuild path
under load; every effect panel's sliders and switches driven while the sound plays (Undo and
Redo), and video playback while scrubbing, seeking and changing speed. It takes minutes, writes
`OUT.md` and `OUT.tsv`, puts its big files in `../AudioCraft-build/stress` (or the temporary
folder) and deletes them, uses settings folders of its own, and never asks for more than half
the free memory. `cargo test stress::` runs a short version of each part.

## Licence and third-party material

AudioCraft is MIT licensed (see `LICENSE`). Every package carries `THIRD-PARTY-LICENSES.txt`:
each Rust crate AudioCraft is built from, with its licence and notice texts, and the vendored
notices (`scripts/third-party-licenses.py` writes it). The AppImage is made with the **AppImage**
project's `appimagetool` and type-2 runtime, kept unchanged in `tools/appimage/` with their
source and SHA-256 in `tools/appimage/SOURCE.md` (checked before every build). The runtime
becomes the start of every AudioCraft AppImage and carries its parts: the AppImage runtime (MIT),
libfuse (LGPL 2.1), squashfuse (BSD-2-Clause), zstd (BSD), zlib (zlib licence) and musl (MIT);
the AppImage holds that list as `APPIMAGE-RUNTIME.md`. All icons are drawn in code; no image assets are bundled.
MIDI devices (Edit > Preferences > Audio Hardware, the MIDI In / Out lights) are opened with the
**midir** crate (MIT); the way AudioCraft opens and reads them is adapted from **AbleCraft**'s
`midi_in.rs` and `midi_out.rs` (MIT, © 2026 AbleCraft contributors).
On Linux the track workers ask rtkit, the desktop's real-time broker, for real-time priority
over D-Bus with the **zbus** crate (MIT, pure Rust; the accessibility support already uses it),
so no D-Bus library is linked.
Scripts run on **Luau** (MIT, © Roblox Corporation, with code from Lua 5.1, MIT, © Lua.org,
PUC-Rio), built from source by the **luau0-src** crate (MIT) and embedded with **mlua** and
**mlua-sys** (MIT, © Aleksandr Orlenko), which use **bstr** (MIT or Apache-2.0) and
**maybe-dangling** (Zlib, MIT or Apache-2.0); their texts are in `THIRD-PARTY-LICENSES.txt`.
The extra colour themes take their colour values from **PhotoCraft** (© 2026 ArtCraft Team and the
PhotoCraft contributors) and **VectorCraft** 0.24.1 (© 2026 ArtCraft Team and the VectorCraft
contributors), both licensed MIT OR Apache-2.0; PhotoCraft's Solarized Dark uses Ethan Schoonover's
Solarized palette (MIT).
Several line icons (folder-open, trash-2, rotate-cw, arrow-left-right) are **Lucide**
icons (ISC licence, © Lucide Icons and Contributors, as shipped with VectorCraft); the licence text
is `vendor/LICENSE-lucide.txt`. The other icons are AudioCraft's own drawings on the same grid.
egui bundles its default fonts (Ubuntu-Light under the Ubuntu Font Licence; Hack under the MIT
licence with the Bitstream Vera licence; Noto Emoji and emoji-icon-font under the SIL Open Font
License / Apache-2.0). Rust dependencies keep their own
licences (MIT and/or Apache-2.0; symphonia is MPL-2.0). The test videos in
`tests/fixtures/video/` are AudioCraft's own synthetic clips (see their README).

### craft-libs

AudioCraft reads and writes audio files with crates from **craft-libs** (storytold/craft-libs):
`craft-audio` (with `craft-media` through it), and videos with `craft-media` (containers),
`craft-video` (pictures) and `craft-audio` (sound, and the MP3 and AAC encoders); no FFmpeg is
bundled. AIFF files are written by `craft-audio`, and the waveform overview and its media cache
are `craft-audio`'s peaks (`peak_file`). Sessions are read with `craft-xml`, every save goes
through `craft-atomic`, and since 1.5.0 the Effects menu's effects play on `craft-audio-dsp`'s
effects (six that craft has nothing of the same kind for stay AudioCraft's; `docs/CRAFT-LIBS.md`
compares their sound), with its loudness meter measuring. Since 1.7.0 AudioCraft's own, original
versions of 28 of them are there too, as "<Name> Classic" beside craft's, on purpose (the person's
choice). They are used unmodified from the
copy in `vendor/craft-libs` at commit `9a8bdc583807628fa0502dbe5f7becd07b5023c5` (main,
2026-12-31; see `docs/CRAFT-LIBS.md`; `craft-audio-dsp` from a copy whose FFT is public),
licensed MIT OR Apache-2.0. Its Apache-2.0 NOTICE reads:

> craft-libs
> Copyright (c) 2026 ArtCraft Team and the craft-libs contributors.
> Licensed under the MIT License or the Apache License, Version 2.0, at your option
> (LICENSE-MIT, LICENSE-APACHE).

The licence texts are `LICENSE-MIT` and `LICENSE-APACHE` in that copy. The third-party material
listed further down its NOTICE (the DWG bridge, colour profiles, dictionaries, the PDF reader's
fonts) belongs to crates AudioCraft does not use. Since step 7 the interface also runs on
**craft-ui** (`craft-ui`, `craft-ui-panels`, `craft-theme`, MIT OR Apache-2.0) and the storytold
egui/winit forks (MIT OR Apache-2.0), and draws text with craft-ui's interface faces, which
`craft-fonts-build` embeds from storytold/craft-fonts (Noto Sans and related families, SIL Open Font
License 1.1); egui's Ubuntu-Light, Hack, Noto Emoji and emoji-icon-font follow them as fallbacks. `craft-audio` decodes FLAC, Vorbis and CAF through symphonia
(MPL-2.0, unmodified).

`vendor/craft-audio-dsp` is a modified copy of craft-audio-dsp (its FFT made public, see
`vendor/craft-audio-dsp/VENDORED.md`); the built-in effects listed as craft-libs come from it.
It stays a copy while craft-libs keeps its FFT private; the plan for what moves next and what stays is the task list in `docs/CRAFT-LIBS.md`.
`craft-audio-dsp` carries its own NOTICE:

> craft-audio-dsp
> Copyright (c) 2026 The Craft contributors.
> Licensed under the MIT License or the Apache License, Version 2.0, at your option.
> This crate contains code from FilmCraft (https://github.com/storytold/filmcraft),
> crates/audio-dsp, Copyright (c) 2026 ArtCraft Team and the FilmCraft contributors, and
> SoundCraft (https://github.com/storytold/soundcraft), crates/dsp, Copyright (c) 2026 ArtCraft
> Team and the SoundCraft contributors, both under the same licences.