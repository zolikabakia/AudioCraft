# Changelog

AudioCraft's version is `MAJOR.MINOR.PATCH`. The only place it is set is `version` in
`Cargo.toml`, and it shows in Help > About and through `audiocraft --version`.

- A round that adds or changes features raises MINOR (1.0.0 → 1.1.0) and sets PATCH back to 0.
- A round of fixes only raises PATCH (1.0.0 → 1.0.1).
- A change that breaks saved projects, settings or the command IDs raises MAJOR.
- 1.0.0 (2026-12-23) declared AudioCraft ready; the versions before it started with 0.

Each version gets an entry here, newest first.

## 1.8.4 (2027-01-02)

Fixes: a waiting change of an assistant's is for what was there when it came in, in everything it uses; files
still being read come into their insert's own step; and effect lanes play and export as they are drawn.

What sounds different: sessions in which an effect lane moves (exports follow it as closely as playback, the
start is at the lane's value, small curves are kept), the Parametric Equalizer's gain above +30 dB, and nothing
else: every other session exports bit for bit as with 1.8.3.

### Fixed
- Assistant: a change that waits (for your Allow, the end of a drag, or a script of its own) is refused when
  what it uses changed meanwhile: the selected track or clips, the time selection, the playhead, what was
  copied (#1046), the step Undo would take back (#1047), a bus or file it named (#1048), the effects a script
  counts (#985), and the session or file in the editor (#1037). What it doesn't use refuses nothing. The Allow
  window names the selected tracks or clips and the step Undo is for.
- Assistant: when a change is denied, refused or fails, or the script it is made in does, what was sent to
  build on it is refused instead of landing on something of yours (#1036, #1031).
- Files still being read when you insert them belong to that insert: one Undo takes back the tracks and all
  the files. One coming in makes no step of its own, so it no longer splits a drag or a held fader in two
  (#1053) or takes Redo away (#1054), and it selects nothing (#1052).
- Exports, bounces and pre-rendered tracks follow a fast effect lane as closely as playback does; they were up
  to 5 dB off (#1050).
- Playback and exports start at an effect lane's value instead of gliding to it, which made a quiet start loud
  for a moment (#1051).
- A lane's small curve is no longer flattened when a far keyframe widens the lane's range (#1013).
- Parametric Equalizer: the gain bar plays up to its end, +40 dB. The Speed of Chorus/Flanger ends at 0.05 Hz and
  the Analog Delay's time at 5 ms, the least these effects do; a lower stored value is said in the effect's
  window. The Classic versions are as they were (#921).
- A plug-in with a setting it no longer has loads its saved state once, not at every knob move (#1049).
- Scripts: `set_playhead` and `set_selection` also move back to where they were at the start (#1043). The Allow
  window shows the name an assistant gives your script (#1044), and four more invisible characters (#1045).

### For developers
- `src/waiting.rs` is new and holds the whole rule for waiting changes: what one can depend on (`Place`), settled
  in `arrive`, compared in `still_there`, and `in_turn`, which tells those behind it when one did not run.
  `commands::uses` says what each command uses; a test finds a command left out.
- `Track::coming` holds the place of a file still being read, in the undo steps too.
- Removed: the old rule in `mcp.rs` (`acts_on`, `ahead_of`, `never_comes`, `waits_in_vain`, `arrived` and their
  calls at each early return), the extra undo steps "Insert Clip" and "Keep Sample Rate" of a late file,
  `put_clip`, and `AutoParam::tolerance`.

## 1.8.3 (2027-01-01)

Fixes: one rule for what an assistant's waiting change means, a keyframe put on a lane's line leaves the
curves beside it alone, and damaged plug-in settings and EQ bands are what they play. The sound is bit for
bit that of 1.8.2, but for those curves and damaged sessions.

### Fixed
- Assistant: changes that wait for your Allow follow what the assistant's own changes before them did, and
  nothing else. It can draw an envelope and then curve one of its keyframes (#1031), or change the file its
  last change opened (#1037). A change meant for a track you denied (#1036), for an effect that is not there
  yet (#1034), or for a setting another effect of the same name took over (#1035) is refused instead of landing
  on something of yours (#1022, #1023).
- Assistant: a batch with many changes no longer stops the window for seconds (#1032).
- Automation: a keyframe added on a lane leaves the curves beside it as they are, unless they would go
  farther than the lane's range; then only as much is taken off as needed (#1013, #1029, #1040).
- A damaged session: a plug-in's setting that is no number is shown, and kept by a new keyframe, at the value
  the plug-in plays. While the plug-in is missing it is not known, and no keyframe is made from a guess
  (#1026, #1042). Undoing a move of it plays what the export plays (#1039). EQ bands past the usual ones
  are repaired as the others (#1027, #1041).
- Linux: a symbol typed with AltGr runs its shortcut also on the key a US keyboard has it on (#1021, #1033).

### For developers
- Scripts: a setting's value is nil while nobody knows it.
- The test for waiting changes is a table: every kind of number against every kind of change before it, for
  every way a change can wait (#1038).
- Removed: the three kinds of places a waiting change could name, with the separate pass over late requests and
  the separate list of numbers; copies of the rack for the Allow text and of the whole session to find one
  keyframe; the second test for the open file's rack; two of three ways to drop a waiting change; the cut of
  a new keyframe's handles in `keep_played`; six copies of the plug-in scan call.

## 1.8.2 (2027-01-01)

Fixes: a damaged session never opens louder than it was, an assistant's waiting change never lands on
another clip or track, and a keyframe added on a cut curve is no spike. The sound is bit for bit that of
1.8.1, but for damaged sessions and that one curve.

### Fixed
- A damaged session: a keyframe that is no number plays as it did before (silence stays silence, #1027), a
  plug-in's lanes stay on their own settings (#1026), and an effect kept from an imported session no longer
  makes the saved session impossible to open (#1015, #1028).
- Assistant: a change that waits for your Allow is refused if its clip, track, effect or keyframe number means
  another one by then, also with Allow all (#1019, #1022, #1023).
- Automation: a keyframe added on a curve that leaves its lane's range no longer stands out as a narrow spike
  (#1013, #1029). The Add tool selects the keyframe it added, so Delete removes that one (#1030).
- AltGr with Space or Enter never presses the button clicked last (#1010, #1025). On Linux a symbol typed with
  AltGr no longer runs the command of the key it is on (#1021).
- zbus and zbus_macros 5.19.3 (a possible deadlock on Linux, RUSTSEC-2026-0752).

### For developers
- Tests that read the screen no longer fail now and then when a character is new on it.
- `scripts/check-build-files.py` checks Cargo.lock too: every package CraftLibs has a copy or fork of must come
  from it (#1020, #1024). The lock file of `tools/craftui-compare` is renewed.
- Removed: the second list of every envelope when a session is opened (thinning and repairing are one pass) and
  its own way to cut values; the second way to find a lane's setting by name in the MCP tools; the separate
  check of held edits, and a second copy of set_curve's keyframe lookup; a second filter of settings that are
  no numbers; the search by time for a keyframe just dropped.

## 1.8.1 (2027-01-01)

Fixes: automation lanes keep what they play, the assistant's changes are what you allowed, AltGr. The
sound is bit for bit that of 1.8.0, but for an automation curve that bends out of its lane's range (see
below).

### Fixed
- One more keyframe never changes the rest of the lane: curves that were never cut stay as they are, and
  what was cut plays on as it did (#1003, #1013). For that a curve that leaves its lane's range is cut
  exactly where it does; before it could play a few percent of the range beside that.
- A lane on a plug-in's setting remembers how far the setting goes, also with keyframes and when the plug-in
  is found later, and no longer grows to a value typed past its knob (#1001, #1002, #1006, #1016, #1017).
- A damaged session: an old Bit Crusher lane in Hz plays as drawn, and no number too large for one keeps a
  saved session from opening again (#994, #1014, #1015).
- Assistant: Repeat Last Command and Play Selected File are refused in a batch after another change, as the
  Allow window could name another command than the one that ran; and they are no longer refused because of
  a change you allowed just before (#1008, #1018, #1019).
- Windows: a symbol typed with AltGr over a digit no longer runs the digit's command, and AltGr+Space is no
  longer Play (#1010; letters with AltGr are Ctrl+Alt since 1.8.0's CraftLibs).

### For developers
- The rule for a lane's range is in the docs of `AutoParam`. `AutoParam::before` is `reach` in the code; the
  file keeps its name.
- `--stress` uses every control of every effect window, in the same order each time, and names one that does
  nothing (#1012). `scripts/check-build-files.py` goes by CraftLibs' own list of copies and forks (#1020).
- Removed: `AutoParam::kept_range`, `curves::keep_within`, `session::bake_within` (now `curves::bake_within`),
  `mcp::batch_runs_script` (now `batch_refused`), a second copy of the keymap lookup in `take_pressed`, of a
  lane's tolerance in three places and of its baking in the export for Audition, and settling after each
  keyframe in two callers.

## 1.8.0 (2026-12-31)

AudioCraft on the newest CraftLibs (`9a8bdc58`, 2026-12-31; before `5e1c6624`, 2026-12-24), with its egui
and winit forks. Sound, shortcuts and saved sessions, presets and settings stay as they were: every
effect, a full session and every file format compared sound bit for bit the same as 1.7.9.

### Changed
- On Windows the preferences and the hand-over file, which can hold access tokens, are readable by your
  account and the system alone, whatever their folder allows.
- Preferences opens in the middle of the window; Help, the Console and Convert Unsupported Files open a few
  pixels from where they did.

### Fixed
- Text with some Hebrew letters could stop the window for good, with fonts that carry no hints of their own
  (#1011).
- Unused pictures leave the graphics memory without waiting for the next time a window is drawn.

### For developers
- `Cargo.toml` names the patched copies craft-libs builds with (`linesweeper`, `usvg`, `simplecss`, `kurbo`,
  `skrifa`), and `scripts/check-build-files.py` checks that list against craft-libs' own. No test changed.

## 1.7.9 (2026-12-31)

Fixes for what the review of 1.7.8 found, most of them about how far an automation lane goes.

### Fixed: automation
- A lane never plays a value it cut before: drawing it anew, or adding a keyframe, let a far too high value
  in a damaged session through, which could be suddenly loud (#1003).
- A lane with keyframes grows to its setting's full range when it gets another one, from a script or with the
  mouse; new keyframes were cut to an old, narrower range (#995, #1001).
- A lane first shown before its plug-in was scanned is saved with the plug-in's real range (#998, #1002).
- A value far too large that an assistant or a script gave a lane of a missing plug-in is forgotten when the
  lane is cleared or drawn anew; the lane stayed that high (#999, #1006).
- Dragging a new keyframe on a track's or the Master's lane is one undo step; it made one for every frame
  (#1009).
- An open lane takes less work per frame: the picker and the lane's tools no longer go through the effect's
  settings (#1005).

### Changed: how far settings go
- Settings of AudioCraft's own effects go as far again as before 1.7.8, and as far as their knobs: 1.7.8 cut
  some at the knob's end, such as DeHummer Q below 5, Notch Q below 1, Noise Gate Threshold above 0 dB and
  Compressor Makeup below -20 dB. Saved sessions, presets and lanes stay as they are (#1004).

### Fixed: AI assistants
- A waiting Play Selected File is refused when another file was picked, or one started, meanwhile, and runs
  when only the current file changed. The Allow question names the file (#996, #1007).
- A waiting Repeat Last Command goes by the command it repeats, and is refused when that is another one by
  then. The Allow question names it, and promises Undo only where that command has it (#1008).

### Code removed
- The assistant tools' own way to widen and keep a lane's range; they use the one the mouse uses.
- The second place that decided whether Play Selected File plays or stops, and a second copy of cutting a
  range to what is safe.
- The lane picker's own look at each lane's name in every frame.
- The renders of every effect at three settings and of a session with busses, sends, automation, track
  groups and clip groups (77 checksums) are identical to the last bit to 1.7.8's.

## 1.7.8 (2026-12-31)

Fixes for what the review of 1.7.7 found. An automation lane without keyframes no longer keeps a name and a
range that can go out of date: they come from its setting, and become the lane's own at its first keyframe.

### Fixed: automation
- A lane without keyframes always goes as far as its setting does now: also after Undo or Redo, when its
  plug-in is found later, and when the setting was far higher for a moment (#989, #999, #1000).
- While a plug-in is missing or not scanned yet, a lane that was saved with its range keeps that one (#998).
- A keyframe added or drawn anew by an assistant or a script is not cut to a guessed range (#988, #995).
- A lane in a damaged session whose range is no number can be used (#994).

### Changed: how far lanes go
- Lanes of AudioCraft's own effects now go as far as the knob in the effect's window. Among them:
  Multiband Compressor thresholds, DeEsser Reduction, the noise reductions' Amount and Reduce By, Loudness
  Meter Target, Phaser Feedback, Simple Filter Gain, Noise Gate, Distortion Drive, DeHummer and Notch
  width, Analog Delay and Echo times, and the gates of the dynamics effects. An assistant can set these settings
  just as far. Lanes with keyframes, saved sessions and presets stay as they are.

### Fixed: AI assistants
- A command that waits goes by what it works on, not by the editor on the screen. Apply Effects Rack is
  refused when another file was opened meanwhile, and session commands such as Mute All run or are
  refused by their session (#990, #996, #997).
- The Allow question names the selection and the playhead the command will use (#997).
- An assistant is told when an effect no longer has the setting of a lane; it was told that the effect is
  gone.

### Code removed
- The refitting of lanes without keyframes (at every undo step, when a session opens and at a redraw), and
  the second look at a lane that a redraw needed for it.
- Two of the three lists of a track's own automatable settings, and two of the three places that worked
  out what a setting is now (`lanes::static_value`, `mcp::automatable`'s own list).
- The list of exceptions for what an assistant's command works on; one table says it for every command.
- The renders of every effect at three settings and of a session with busses, sends, automation, track
  groups and clip groups (77 checksums) are identical to the last bit to 1.7.7's.

## 1.7.7 (2026-12-31)

Fixes for what the review of 1.7.6 found, all of them side effects of its fixes.

### Fixed: AI assistants
- An assistant's change that waits, for the end of your drag or for your Allow, is refused when you have
  gone to another session, file or editor meanwhile: it went into the one you had just opened (#986, #990).

### Fixed: automation
- An automation lane that is drawn anew keeps its high and low values when the plug-in is missing or not
  scanned yet; they were cut to the range from 0 to 1 (#987, #988).
- Dragging a clip no longer stutters in a session with automation lanes without keyframes on plug-ins
  with many settings (#989).

### Fixed: sessions
- After a session is opened again, a new clip is in no old clip group (#991).
- A bus in a damaged session file, where another track has the same id, keeps its sound (#984, #992).
- Closing a Sample Rate Mismatch question leaves out its own file at once, says so in the status bar, and
  has no part in the next file's question (#993).

### Code removed
- The separate mark for a waiting file that is being asked about, and what set, reset and compared it.
- The look through all of an effect's settings, in every frame of a drag, for each lane without keyframes.
- No code that makes sound was changed: 225 renders (every effect at three settings, and a session with
  busses, sends, automation, track groups and clip groups, also saved and opened again) are identical to
  the last bit to 1.7.6's.

## 1.7.6 (2026-12-31)

Fixes for what the review of 1.7.5 found. Putting files into a session has fewer rules than before, and
they stand above the code.

### Changed
- AudioCraft never removes a track by itself. When a file you put on a new track can't be read, is
  closed or is left out at its Sample Rate Mismatch question, its track stays, empty, and the status bar
  says so. Redo, the numbers of the other tracks and an open effect window stay as they are (#961, #978,
  #979, #980, #981).

### Fixed: files put into the session
- A stereo file is heard in stereo on its new track, also when you changed something on that track while
  the file was read, or when another file failed there first (#969, #975, #977).
- When the track of a file is removed while its Sample Rate Mismatch question is on the screen, the
  question goes too, and no answer changes the file, the session or another clip. It is asked again when
  Undo brings the track back (#976).
- Files that are read already and go on new tracks together are one undo step, tracks and clips (#982).

### Fixed: tracks
- A drag whose track is removed meanwhile ends when you let the mouse button go (#983).
- Two tracks or clips with the same id in a damaged session file get their own when it is opened, so
  their controls are no longer tied together (#984).
- An automation lane without keyframes reaches as far as its setting's value again (#974, #987).

### Fixed: AI assistants
- An assistant's change that waited while you dragged is refused only when a track, clip or effect it
  names by number is another one by then (#970, #985, #986).

### Code removed
- The removal of a file's new track, the comparison with the track as it was made, its undo step and the
  wait for the end of a drag; the comparison of every track and clip for an assistant's waiting change.
- Copies merged into one: putting a clip on a track (twice), what ends a drag of the tracks (twice),
  finding the highest id of an opened session (twice), and what counts as running a script (twice).
- No code that makes sound was changed.

## 1.7.5 (2026-12-31)

Fixes for what the review of 1.7.4 found: nothing on the screen moves under your hand when a file lands,
and two automation lanes of one effect move together.

### Fixed: files put into the session
- Files put on new tracks have their tracks at once, in the order you gave, as one undo step; each
  file lands on its own when it is read. No track comes in between others later, so a knob, a fader or
  a track name you hold stays that track's (#957, #961, #969). The track of a file that is left out
  goes again, unless you have done something with it.
- Controls in the track headers and the Mixer belong to their track, also when a track comes in above
  them (#969).
- Relink Media reaches every open session: clips, undo steps and files still on their way into a
  session you have put aside (#971).
- A session made for a file (Insert into New Multitrack Session, or Insert Files with none open) takes
  the file's sample rate and bit depth, also when the file is still being read: nothing is asked
  (#972).

### Fixed: effects
- Two lanes on slow settings of one effect, such as two points of the FFT Filter, both follow while
  they move. The second stood still until the first stopped (#966, #973).
- Automation of an older session's Bit Crusher rate that is drawn anew after Rate Divide is set is
  read as Rate Divide, whoever draws it. A lane still in Hz says so in the menu and to an assistant
  (#967, #974).

### Fixed: AI assistants
- An assistant's change that waited while you dragged is refused, with the reason, when you moved the
  tracks or clips it names by number (#970).

### Security
- The D-Bus crates of the Linux version are updated for two published advisories (RUSTSEC-2026-0740,
  RUSTSEC-2026-0741): zbus and zbus_macros 5.19.2, zvariant 5.15.2, zvariant_utils 4.2.1.

### Code removed
- The order of late files kept in the waiting list, the wait of a new track for the end of a drag,
  and adding a track between others for it.
- The rule that put a refused automation value back, and the second place that renamed empty lanes.
- The track numbers kept during a track drag; the Mixer's faders known by their place on the screen.
- Copies merged into one: whether a clip plays a file (four times), whether a session is empty (three
  times), making a session for a file (twice), and following a relinked file.
- The sound of every effect was compared before and after: the same to the bit.

### Tests
- Four tests of the track workers no longer depend on how busy the computer is (#799, #806, #807,
  #808): on a loaded one, no worker got to a track within their few blocks.

## 1.7.4 (2026-12-31)

Fixes for what the review of 1.7.3 found: files put into a session land at once and never get lost, and
automation stays right in a few rare moments.

### Fixed: files put into the session
- Several files put on new tracks land as soon as each is read, still in the order you gave: a long
  one holds up no other. Those still being read stay with their session when you switch to another
  one, and Close Unused Media leaves them open (#957, #961).
- A file that was missing (*Offline*) and is back is read again when you drop or insert it. If it is
  still missing, the status bar says so, where nothing happened before (#960).
- Nothing is put into a session while the Save Changes question about it is up (#962).

### Fixed: effects and scripts
- Playing on from another place right after an effect was changed never starts with the old effect
  (#956, #965).
- A value an automation lane has already left is not played later, when another lane of the effect
  moves or its rack is changed (#953, #966).
- Automation in Hz of an older session's Bit Crusher works all the way down to 0 Hz after Rate Divide
  is set (#955, #967).
- A held Ctrl+Enter is one press also when the window is slow (#958, #963).

### Code removed
- The second waiting list for files with another sample rate, and the rule that a new track waits for
  the files before it.
- The rule that a Bit Crusher value over 50 means Hz.
- Copies merged into one: finding or opening a file for the session, reading an effect lane's place
  from its name, a file's rate and bit depth, adding a track between others, and when a flush of the
  effects may be made (the waker's own check and the Script editor's look at held keys are gone).
- The sound of every effect was compared before and after: the same to the bit.

### Tests
- Held keys on another shortcut, a key let go over another window, and a session opened with a slow
  and a fast file are tested now (#964).
- The test of the late block count no longer depends on how busy the computer is (#968).

## 1.7.3 (2026-12-30)

Fixes for what the review of 1.7.2 found: automation of a reverb's room or a filter's curve is heard
while it moves, without dropouts, and several files at once land on their tracks in order.

### Fixed: effects
- A lane on the room of the rack's Convolution Reverb plug-in, or on a curve of its FFT Filter
  plug-in, is heard while it moves. It stayed on the old value until the lane stopped, and it could
  make playback drop out (#927, #951).
- An export follows such a lane exactly, where it lagged behind and left values out (#952).
- A lane that swings to and fro quickly no longer risks a dropout, and it always ends on its last
  value (#932, #953).
- Moving a fader while such a lane plays no longer makes the window stutter (#954), and a change made
  while a track is late no longer risks a dropout (#930, #956).
- Rate Divide on an older session's Bit Crusher is the same on every sound device: 2 stays 2. Its old
  automation in Hz still works (#929, #955).

### Fixed: files and scripts
- Several files put on new tracks (Insert Files, or dropped below the last track) are on them in the
  order you gave, whichever is read first. A file that can't be read leaves no empty track (#957).
- Holding Ctrl+Enter or Ctrl+Shift+Enter a moment too long counts as one press: it only shows a script
  that was out of sight, and runs one in sight once (#947, #958).

### Code removed
- One record per effect says what is being worked out for it, in place of five lists kept in step, a
  second copy sent back with an answer, and the rules for when a lane's value counts as set.
- Copies merged into one: which effects a chain should hold (asked before and after the lock), bringing
  a track's, a clip's and the Master's chain up to date, walking through every chain, handing things
  over to be freed, a waiting file's way onto its track, a reverb's Dry and Wet knobs, and the names
  beside an effect's settings.
- The sound of every effect was compared before and after: the same to the bit.

### Tests
- The new tests play the lanes through the real playback path, with a late builder and fast swings, and
  Insert Files is tested through its command (#959).

## 1.7.2 (2026-12-30)

Fixes for what the review of 1.7.1 found: no dropouts when a reverb's room changes, an Allow window
that hides nothing, and nothing changed any more on tracks you can't see.

### Sounds different
- A Hard Limiter ceiling that jumps below -24 dB no longer bursts louder for a moment (#912, #931).
- A DeHummer lane coming back to 50 or 60 Hz no longer rings out old hum (#935).

### Fixed: effects
- Changing the Convolution Reverb's room or an FFT Filter's curve in a rack, a dialog or the plug-in
  dock no longer risks a dropout, and neither does adding or loading such an effect: what takes long
  is worked out before the audio is touched. The rack's own Convolution Reverb and FFT Filter
  plug-ins work the same way (#911, #927, #930).
- The newest room or curve is the one you hear: when a lane goes back to its old value, when the
  sound gets more channels, and when you change it while stopped and press Play (#932, #933, #934).
- Rate Divide on an older session's Bit Crusher is kept and leaves its automation lanes on their own
  settings (#925, #929).
- The DeEsser's graph follows Max Reduction (#928), and the small Track EQ graph in the track header
  draws every equalizer (#949).

### Fixed: tracks and groups
- Nothing is changed out of sight. Tracks folded in a group or hidden with the eye are skipped when
  you drag clips up or down, drop files, insert files or fit the tracks to the window. Paste, the
  track commands and the volume automation commands on such a track do nothing and say why
  (#942, #943, #945, #948).
- What you picked is let go when its track is folded or hidden, keyframes included, and a group's
  header picks only the tracks you see, so Delete never removes anything else (#944, #946).
- A file dropped on a group's header goes to the group's first track, not to a new track at the
  bottom. A folded group takes no files and says so (#941).
- Clear All Solos and Mute / Unmute All Tracks include the groups' own buttons (#940).

### Fixed: scripts and the assistant
- An assistant can no longer hide a script run in a batch of steps: such a batch is refused, so the
  Allow window always shows the code that will run (#886, #936).
- Names, lists and every other value in the Allow window show invisible characters (#897, #937, #938).
- Ctrl+Enter and Ctrl+Shift+Enter no longer run a script you can't see: with the Script window
  closed they open it, and the next press runs it (#947).

### Code removed
- Copies merged into one: opening files onto tracks (drop and Insert Files), the check for a track
  on screen, letting go what is out of sight, an equalizer's curve (three versions), bringing an
  effect chain up to date, which track a keyframe is on, the start of a handle drag, the input
  streams of the main and the extra devices, the gate-and-limiter, reverb and delay graphs, and the
  Stereo and Mono input menus.
- The sound of every effect was compared before and after: the same to the bit, except where a fix
  above changes it.

### Tests
- The reverb test times only its own work, so a busy PC can't fail it (#939), and three
  track-group tests that could not fail now can (#950).

## 1.7.1 (2026-12-30)

Fixes for what the review of 1.0.6 to 1.7.0 found: silent bounces with track groups, level cuts that
played too loud, scripts that could freeze or close AudioCraft, and assistant scripts that could
run without asking you.

### Sounds different
- **DeEsser:** it cut treble almost all the time at its default settings. Its Threshold now acts
  close to how it did up to 1.4.0, so only sharp "s" sounds are cut (#915).
- **Level cuts below what craft's effects can do** (a make-up or output lane fading to silence, a
  Hard Limiter ceiling below -24 dB, Mastering turned down) now play as quiet as asked, not up to
  tens of dB louder (#912). A Dynamics limit holds while the make-up moves (#919).
- **Settings craft's effects can't play now sound as set again:** extra Parametric Equalizer bands,
  a DeHummer at another frequency than 50 or 60 Hz, and FFT Filter curves of more than eight points
  play on AudioCraft's original effect, and the effect's window says so (#920, #923, #924).

### Fixed: effects
- Changing the Convolution Reverb's room or an FFT Filter's curve while playing no longer risks
  dropouts; the new one fades in (#911, #916).
- A setting no longer stays at its old value after a curve or band list gets shorter (#917), and
  adding an effect in front of another no longer cuts the other one's tail (#918).
- Effects on files with more than two channels are made ready before they play (#922).
- An older session's Bit Crusher keeps a Rate Divide you set, and follows its sample rate while it
  plays (#925, #926).
- Knobs end where the effect does (Multiband crossovers, DeEsser, flanger Width, Scientific Filter
  order, Reduce By, Cabinet). A stored value past the end is kept, and the window says how it plays
  (#921).

### Fixed: tracks and groups
- Bounce Track no longer writes a silent file when the session has track groups (#914).
- A pre-rendered track in a muted group is heard again once the group is unmuted (#913).
- Picked tracks, effects and keyframes stay the ones you picked after an undo, a move, a grouping or
  a script (#894, #906, #908).

### Fixed: scripts and the assistant
- Every assistant script goes through the same checks as its other tools: one sent without an id
  runs nothing, and the Allow window shows the text that will run, with invisible characters made
  visible, and checks it again when you allow it (#885, #886, #896, #897, #909, #910).
- A trial run no longer writes over the Script window's text (#887). A script whose request timed out
  is not applied (#895).
- A script can no longer close or freeze AudioCraft with a trick table, a very long name, a very long
  text search, an endless error text or millions of copied clips (#888, #890, #891, #892, #898).
- A script that only reads leaves the playhead and the undo list alone (#889). Tracks, groups and
  busses with the same name are told apart (#899), adding one volume or pan point keeps the other
  points' curves (#904), and the assistant is told a track's new place (#907).
- The Script window keeps long drafts and the last words typed, follows a renamed or deleted
  script, and no longer reads the Scripts folder on every frame (#900 to #903). Taking a screenshot no
  longer replaces your draft (#905).

### Security
- The Linux desktop library zbus is 5.19.1 (RUSTSEC-2026-0724). The Linux font library
  owned_ttf_parser is 0.25.3 instead of the withdrawn 0.25.1, with ab_glyph 0.2.33, which goes with it.

### Code removed
- Copies merged into one: the "did you mean" errors, the reading of the session in scripts, the
  limits that stop a script, names cut to 64 characters, the check of an assistant's request and
  its arguments, a script file's name, the note "Assistant wrote ... lines", clearing the picked
  keyframes, and the fade between two effects.
- Dead or needless: an unused dialog check, the per-slot copy of the effect update, several copies
  of whole sessions, scripts and sounds made only to be read, and comments that described other code.
- The sound of every effect was compared before and after this clean-up: the same to the bit.

### Tests
- Each fix has a test that fails without it (#890 and #892 could not be shown that way:
  ISSUES(63).md says why).

## 1.7.0 (2026-12-29)

**Fixed: Dynamics and Dynamics Processing could play much louder than set.** Their make-up gain
was passed to craft's effect in the wrong place since 1.5.0. On Dynamics a make-up below 0 dB
(from an automation lane or a script) was turned into 0 dB, so it played up to 30 dB louder than
asked. On Dynamics Processing the make-up came after the "Limit At" ceiling, so a boost went past
the limit. Both now come before the limit, as they always did in AudioCraft.

### Changed
- The original effects are now called **Classic** ("Reverb Classic", "Use the Classic Version").
  1.6.0, which called them "Extra", was never released: on GitHub's slower Linux machine one
  script test asked a very large text replacement to finish within the script time limit (it is
  allowed to reach it now). Sessions,
  automation and shortcuts made with 1.6.0 open unchanged, and scripts and the assistant still
  understand "Reverb Extra".
- Every note says plainly that the Classic version is AudioCraft's original one.

### Added
- Classic versions of Dynamics, Dynamics Processing and Single-band Compressor (28 in all). They
  sound about the same as craft's as they open; once their settings change, the Classic ones are
  mostly a few dB louder (their limit clips instead of limiting, their expander is gentler).

### Fixed
- Automation lanes now follow an effect turned into its Classic version (they stopped playing).

### Tests
- The three new Classic effects are compared with 15 sounds rendered by 1.4.0 itself; new tests
  check the make-up and limit of both dynamics effects, and what 1.6.0 saved.

## 1.6.0 (2026-12-29)

**AudioCraft's own effects are back, beside craft's.** You asked for the old effects back with
notes ("like reverb extra"). Each effect that 1.5.0 changed now comes in two versions: the plain
name is craft's (as in 1.5.0, still the default), and "<Name> Extra" is AudioCraft's original,
which sounds exactly as it did up to 1.4.0.

### Added
- 25 Extra effects, each right under its counterpart in the Effects menu and the rack's list:
  Hard Limiter, Multiband Compressor, Tube-modeled Compressor, Analog Delay, Delay, FFT Filter,
  Graphic Equalizer (10, 20 and 30 bands), Parametric Equalizer, Chorus, Chorus/Flanger, Flanger,
  Phaser, Adaptive Noise Reduction, Automatic Click Remover, DeNoise, DeReverb, Hiss Reduction,
  Convolution Reverb, Full Reverb, Reverb, Studio Reverb, Surround Reverb, Guitar Suite,
  Mastering and Vocal Enhancer. They have their old settings back (the Reverb's Width, the
  Tube-modeled Compressor's Drive, the Guitar Suite's Tone, the Hiss Reduction's Above).
- A short note on both versions says how they differ, in the effect's window and as the menu
  entry's tooltip (the full list is in docs/CRAFT-LIBS.md).
- **Use the Extra Version** (the effect's window, the rack slot's menu, or the command
  `rack.use_extra_version`): turns craft's effect into its Extra with every setting and
  automation lane. One undo step. Nothing is changed by itself.
- The Extras work everywhere effects do: racks, presets, automation, export, scripts
  (`add_effect("Reverb Extra")`), the assistant's tools, and each has its command.

### Changed
- A session from 1.4.0 or earlier keeps its old Width, Drive, Tone and Above values when you save
  it (1.5.0 dropped them); craft's effect's note says when a session holds one, ready for its
  Extra.

### Not included
- Effects that sound about the same at their default settings (Amplify, Simple Filter,
  Single-band Compressor, Noise Gate, Distortion, DeHummer, Stereo Expander, DeEsser, Dynamics,
  Dynamics Processing, Channel Mixer, Notch Filter, Scientific Filter) have no Extra. The
  SoundCraft Ring Modulator and Bit Crusher have none either: that code came from SoundCraft, not
  AudioCraft.
- AudioCraft 1.5.0 and older cannot open a session that uses an Extra: they say which part they
  can't read and change nothing.

### Tests
- Every Extra is compared with 87 sounds rendered by 1.4.0 itself (the same to the bit on
  Windows, the same levels elsewhere); 1.4.0's own tests of that code are back; new tests check
  the notes against the settings, the commands and the docs, odd stored values, the old saved
  settings, saving and opening, and Use the Extra Version with its undo.

## 1.5.0 (2026-12-29)

**Existing sessions that use these effects can sound different.** The person chose craft-libs'
effects over AudioCraft's own (2026-12-25): 38 entries of the Effects menu (34 kinds of effect)
now play on craft-audio-dsp's. Their settings, menu entries, command IDs, saved sessions,
automation and undo stay as they were; the sound is craft's. At the default settings, compared
with 1.4.0:

- Delay: about 3 dB quieter (the dry sound now fades as Mix goes up).
- Reverb: a different reverb, a little quieter; its Width setting is gone.
- Chorus: three voices, about 4 dB quieter. Chorus/Flanger: about 4 dB quieter.
- Flanger: wider stereo movement.
- Phaser: slightly quieter.
- Analog Delay: about 6 dB quieter; the left echo comes a little earlier; the tone control has
  three steps.
- Multiband Compressor: about 3 dB louder.
- Tube-modeled Compressor: about 5 dB quieter; its Drive setting is gone.
- Studio Reverb, Full Reverb, Surround Reverb: a different reverb (Full Reverb about 2 dB quieter).
- Convolution Reverb: different built-in rooms.
- Guitar Suite: a different amp sound, about 8 dB quieter; its Tone setting is gone.
- Mastering: about 2 dB quieter. Vocal Enhancer: about 5 dB quieter.
- Adaptive Noise Reduction and DeNoise: gentler (they take away less); Adaptive Noise
  Reduction's amount is gone.
- Hiss Reduction: works on the whole sound (its Above frequency is gone), a little quieter.
- DeReverb and Automatic Click Remover: a different method, about the same level; DeReverb's
  Reduce By is gone.
- Hard Limiter: looks ahead about 5 ms. FFT Filter, DeNoise, DeReverb, Convolution Reverb, the
  Click Remover and the noise reduction delay the sound a little; playback makes up for it.
- Processor use: the effects together take about 45 % more than in 1.4.0 (the 64-track stress
  test at 192 kHz keeps 1.43x real-time headroom, was 1.7x). Convolution Reverb takes about 4.5
  times as much (shorter pieces: less delay); Multiband Compressor and Guitar Suite about 2.5
  times; Phaser and the equalizers far less.
- Parametric Equalizer: its high- and low-pass have fixed slopes (their Q does nothing).
  Graphic Equalizer: the bands sit at the standard centres.
- Ring Modulator and Bit Crusher (SoundCraft): craft's versions; the Bit Crusher has no Noise and
  at most 16 bits.
- About the same: Amplify, Simple Filter, Single-band Compressor, Noise Gate, Distortion, DeHummer,
  Stereo Expander, DeEsser, Dynamics Processing, Dynamics, Channel Mixer, Notch Filter, Scientific
  Filter.

The whole table (old engine, new effect, how each setting is mapped) is in docs/CRAFT-LIBS.md.
Echo, Speech Volume Leveler, Center Channel Extractor, Graphic Phase Shifter, Automatic Pitch
Correction and Automatic Phase Correction stay AudioCraft's (craft has nothing of the same kind);
the Loudness Meters now measure with craft's BS.1770 meter. A setting with no counterpart in
craft's effect left its dialog; values saved before still load and are ignored, and saving a
session again leaves them out.

### Added
- **View > Show RMS in Waveform** (#667, the person chooses whether it stays): inside the
  waveform, a lighter band shows the RMS level from the overview's mean square, in the Waveform
  editor and the Multitrack clips. Off by default (`view.show_rms`, a saved preference;
  `--rms` for screenshots).

### Changed
- craft-libs updated to `5e1c6624` (2026-12-24; the egui and winit forks stay), and
  `vendor/craft-audio-dsp` refreshed from it (only its `pub mod fft` change kept). Nothing visible
  changed but the demo's waveform in two README screenshots (its Reverb is craft's now).
- Labels with " & " show as written.

### Removed
- AudioCraft's own versions of the swapped effects, about 3,200 lines of `src/dsp.rs`,
  `src/fx2.rs` and `src/fx3.rs`: the Freeverb-style reverb tank (`Freeverb`, `Comb`, `Allpass`),
  the studio reverb (`StudioReverb`), the convolver and its made-up rooms (`Convolver`,
  `synthetic_ir`), the filter chains and banks (`FilterChain`, `Bank`, `graphic_bank`,
  `scientific_bank`, `band_filters`), the FIR filter (`Fir`), the delays and modulation (`DelayFx`,
  `ModDelay`, `Phaser`), the dynamics (`Comp`, `Limiter`, `Dynamics`, `DynamicsProc`, `TubeComp`,
  `Multiband`, `Maximizer`, `DeEsser`), the colouring (`Distort`, `Drive`, `Exciter`, `Widen`,
  `Width`, `ChannelMixer`), the spectral noise tools (`Spectral`, `SpecCh`, `SpecMode`,
  `denoise_delay_ms`), the click remover (`ClickRemover`, `declick`) and their helpers.

Tests: the conversions and every swapped effect in `src/fxcraft.rs` (finite whatever is stored,
undo and redo, every setting 1.0.6 saved still loads: `settings_saved_by_1_0_6_still_load`,
`sessions_with_old_effect_settings_save_and_open`), `every_effect_works_from_scripts_automation_and_undo`,
`issue667_*`, and `tests/golden/menu-effects.json` (the new sound, recorded on Windows; compared
exactly there, by level elsewhere).

## 1.4.0 (2026-12-29)

### Added
- **The Script window (#883, round two).** Window > Script (also Multitrack > Scripts > Script
  Window) opens a dockable panel where you write and run scripts: an editor with line numbers,
  Luau colours, indent on Enter, find (Ctrl+F) and its own undo (Ctrl+Z there never undoes the
  session, and AudioCraft's shortcuts wait while you type; Escape leaves the editor); Run
  (Ctrl+Enter; one undo step named after the script), Trial Run (Ctrl+Shift+Enter; nothing is
  changed, the changes it would make are listed), Stop, New, Open, Save, Saved scripts, Examples
  (the tested examples of docs/SCRIPTING.md, one line each) and Help (the API page, searchable).
  The output, the changes and errors show under the editor; clicking an error goes to its line,
  marked until edited. Saved scripts are `.luau` text files in a Scripts folder beside the settings
  (rename, delete, Open Scripts Folder; Multitrack > Scripts runs one with a click); names are made
  safe, files stay in that folder, damaged, huge or non-text files are refused. Unsaved text
  survives closing the window and restarting, and is never dropped without a question.
  Another script the assistant writes there never gets an open saved script's file: Save asks for
  a name.
- **Shared with an AI assistant:** `get_script` and `write_script` (MCP), and `run_script` runs
  the window's text when given no code; code it sends shows in the window. You watch it write (the
  window can open by itself, Preferences > Control Surface, never taking the keyboard focus); its
  lines are marked in the margin until you edit or run them. It never writes over you: a write
  based on an older version is refused with the current text, and while you type or have unsaved
  text its version waits beside yours ("Assistant's version": Take It / Keep Mine); one Ctrl+Z in
  the editor takes its writing back. Control, invisible and bidirectional characters it sends show
  as visible escapes. Script files are written, renamed and deleted only by you.
- Commands: `window.script`, `script.run`, `script.trial`, `script.new`, `script.open`,
  `script.save`, `script.save_as`, `script.rename`, `script.delete`, `script.open_folder`,
  `script.help`, `script.find`, `script.take_assistant`, `script.keep_mine`.
- `--scriptshot narrow|wide|floating|error|trial|assistant` for screenshots; docs/SCRIPTING.md
  gains "Your first script" and "The Script window".

### Fixed
- A script inside one library call that can't pause (a sort with a slow comparison, a complicated
  string pattern) held the window until its time limit (up to 10 s): it now stops 250 ms past its
  slice (260 ms measured) with a clear message. `table.sort` takes at most 1,000,000 items (about
  0.1 s); a library error no longer brings a stack trace, and names its line.

Tests: `src/tests_script_window.rs`, `library_calls_never_hold_the_window_long`.

## 1.3.0 (2026-12-28)

### Added
- **Scripts, round one (#883): the engine and the assistant's tools.** An AI assistant can run a
  Luau script (`run_script`) that does a whole edit in one go; `script_help` gives the API
  (`docs/SCRIPTING.md`, whose every example a test runs). A script works on a copy of the session:
  with no error its changes go in as one undo step ("Assistant: <name>"); an error, a limit (10 s
  of script time, 64 MB, 64 KB of output, 200,000 edits) or Stop (Multitrack > Stop Script,
  `script.stop`, shown while a script runs) changes nothing. A trial run only lists what would
  change (it counts as reading); a run needs the Edit level, and at the levels that ask the Allow
  window shows the script's name and whole code. If the session is edited while a script runs, its
  result is not applied over the edit. Scripts run in Luau's sandbox in a fresh state each time,
  a slice per frame on the window's thread: the window never waits, the audio thread is never
  touched. The API (session, tracks, clips, groups, markers, selection, playhead, tempo, volume and
  pan automation, effects, print, a seeded random) uses the same editing functions as the
  assistant's tools; wrong names give the line and "did you mean". A script editing 5,000 clips
  (15,000 edits) took 23 ms here.
- Luau (MIT) through mlua 0.12.3 (MIT), vendored with luau0-src, bstr and maybe-dangling.

### Changed
- The assistant's editing tools (set_track, add_track, remove_track, set_clip, move_clip,
  remove_clip, add_marker, add_effect, set_effect, set_routing, set_automation) are now functions
  on the session that scripts share; their answers are unchanged.

### Fixed
- Delete Track, Clear Automation and Select All Clips in Selected Track refuse a current track
  folded in its group (Delete Track deleted it out of sight). Test:
  `commands_on_a_folded_current_track_change_nothing_unseen`.

Tests: `src/tests_script.rs`.

## 1.2.0 (2026-12-28)

### Added
- **Multitrack: track groups (round one).** Group Tracks (Ctrl+Shift+G, the track header's menu,
  Multitrack > Track) puts the picked tracks, or the current one, in a group: a header row above
  them with its name (typed in place), colour, track count, Mute, Solo and a fold arrow. Folded,
  the tracks collapse into that row, which shows their clips as small blocks; Alt+click folds or
  opens every group. Folding is saved with the session and is never an undo step. Tracks are
  dragged into and out of a group by their colour strip (a set-in line in the group's colour
  shows a drop inside), a group by its header's strip; Ungroup keeps the tracks, Delete Group
  asks whether they go too. A group never changes the sound by itself: its Mute and Solo act as
  if every member had them on (through busses and sends too), and a session without groups plays
  bit for bit as before. Commands: `track.group`, `track.ungroup`, `track.group_fold`,
  `track.group_fold_all`, `track.group_delete`. The assistant (MCP) sees each track's group and
  sets it by name. Not in this round: a group's own volume, effects or bus, groups inside groups,
  folding in the Mixer.
- **Files:** sessions keep their groups (`track_groups`, and `group` on a track; neither is
  written for a session without groups). An older AudioCraft opens a grouped session with every
  track, without the groups. A damaged file's groups are repaired. A .sesx save writes the tracks
  ungrouped with their group's mute and solo, and the compatibility window says so.
- `--groupshot open|folded|selected|narrow`: a diagnostic for screenshots of a group.

### Changed
- The Multitrack editor lays out its rows in one place (group headers, tracks; folded and hidden
  ones take no room) for drawing, scrolling, the vertical navigator, fit-all, drops and the
  anchors that keep the view still when heights change.
- Move Track Up/Down: inside a group a track changes places with the next member, at the group's
  edge it leaves the group, and an ungrouped track passes a whole group. Shift+click on a track
  header no longer picks hidden or folded tracks in between.

Tests: `src/tests_groups.rs` and the unit tests in `src/tgroups.rs`.

## 1.1.0 (2026-12-28)

### Added
- **Multitrack: Same Height for All Tracks.** Double-click a track's bottom border and every
  track takes that track's height; the border under an open automation lane gives its lane's
  height too. Minimized and hidden tracks stay so and take the height for when they are opened
  or shown; a minimized track that is double-clicked opens. One undo step; the border stays
  under the mouse. Also a command (`track.height_to_all`) in the track header's menu, beside
  the Height entries. Tests: `double_click_on_a_track_border_gives_every_track_its_height`,
  `double_click_under_a_lane_or_on_a_minimized_track`, `double_click_keeps_the_border_under_the_mouse`,
  `same_height_for_all_tracks_command`.

### Fixed
- **Multitrack, track borders:** dragging a track's bottom border logged "Resize Track" but no
  track changed height. A hidden track still had a border zone (on the border of the visible
  track above it, and it took the drag), and with its automation lane open it also had a lane
  lying over that track. A hidden track now has no row, lane, border or hit area, and a click on
  a row's edge never picks one. Test: `hidden_tracks_never_take_a_visible_tracks_border_drag`,
  `a_click_on_a_rows_edge_never_picks_a_hidden_track`.
- **Multitrack, open automation lane:** a press right on the border between a track's clips and
  its open lane (or on the lane's bottom border) did nothing: the lane's click area covered half
  of the border's zone. It now stops 3 points short of both borders; its keyframes and line stay
  clickable. Test: `the_border_over_an_open_lane_resizes_the_track`.
- **Undo:** a border drag that ends at the height it began with adds no "Resize Track" step and
  no longer renames the step before it. Test: `a_border_drag_that_changes_nothing_logs_nothing`.

## 1.0.7 (2026-12-28)

### Fixed
- **Multitrack, Master volume lane:** with the view scrolled or zoomed past a keyframe (or the
  start of the envelope), the Master's yellow volume line ran left out of its lane over the
  Master's header (volume knob, fx, output name). The lane, its line and its name are now drawn
  clipped to the lane, like the tracks' lanes. Test: `the_master_volume_line_stays_inside_its_lane`.

## 1.0.6 (2026-12-24)

### Fixed
- **CI (#882):** the macOS open-files check also fails when the path that arrived is not the
  file it opened (before, any text passed). Test: `issue882_the_open_files_step_checks_the_path_that_arrived`.

Full test suite (`cargo test`, one thread): 1154 tests in 98.3 s.

## 1.0.5 (2026-12-24)

### Fixed
Fix run 1.0.5: the last small items in ISSUES(20).md. Each fix has a test that fails without it.
- **MIDI Out (#880, #879):** a second Rescan while the output is still closing keeps waiting
  for it (it opened the port at once and found it held), and an idle window opens the output
  once the device lets go (the frame comes back every 100 ms meanwhile).
- **Start-up files (#881):** a file typed with a relative path in a terminal and handed over
  by AppKit with its full path opens once.
- **CI (#881):** the macOS open-files check now fails the job when the file is not received
  (both macOS runners showed it received).

Full test suite (`cargo test`, one thread): 103.2 s before, 94.1 s after.

### Changed
- Cleanup with no change in behaviour: `has_session_ext`'s doc comment, which 1.0.4 left on
  top of `start_files`, is back on its own function; the three MIDI tests with a hanging
  output share one stand-in (`hung_output`), which replaces their three copies of its set-up
  and `hang_once`.

## 1.0.4 (2026-12-24)

### Fixed
Fix run 1.0.4: the issues left (ISSUES(23).md) worked through; #380 and #667 left as they are.
Each fix has a test that fails without it.
- **MIDI Out (#879):** Rescan while a driver still hangs in a send says MIDI Out is still
  closing and opens it again once the device lets go (it stayed "could not be opened").
- **macOS (#878):** Finder's open-files handler is set so AppKit reads it, and a file given both
  on the command line and by AppKit opens once; CI asks AppKit for the event on both Macs and
  reports the result (it cannot fail the build until proven).
- **Start-up files (#877, #875):** the files a start opens, with those Finder handed over before
  the window existed, are worked out in one place and tested there.
- **Tests (#876, #869):** the worker park is counted inside `Rest::park` again (per pool), and
  #748's second check says the state a next failure needs. The rare failures (#747, #748, #763,
  #868) were run again in full-suite order: none failed.

Full test suite (`cargo test`, one thread): 100.5 s before, 96.8 s after.

### Changed
- Cleanup with no change in behaviour or sound (cleanup-c9 I2-I7; render hashes the same as
  1.0.3's). Removed or merged: the test-folder sweep's non-test stubs, three stale docs, the
  dialog id list written by hand beside `opening_dialog` (one guard arm now), the compressor
  knob bank written twice (`compressor_knobs`), the "make the session unsaved" block (9 copies,
  `change_session`) and 23 local imports in the tests. In the files the fixes touched: the two
  copies of #748's diagnostic text. I1 skipped (the Option is needed by #879's `close`).

## 1.0.3 (2026-12-24)

### Fixed
Fix run, cycle 3 after 1.0: the whole issues list (ISSUES(31).md) worked through; #380 and #667
left as they are. Each fix has a test that fails without it.
- **macOS starts again (#862, High).** 1.0.2's Finder handler replaced winit's application
  delegate and every start aborted; winit's delegate now stays, and the open-files method is
  added to it.
- **A quick slider drag in a track's, the Master's or a clip's Rack Effect window is one Undo
  step (#863)**, as it already was for a file's rack.
- **The Track EQ's gain is a named slider to screen readers (#864)** (its test failed on Linux).
- **Linux (#871):** a real-time request that timed out stays tracked, so a late grant can still
  be put back.
- **MIDI Out (#872, #873):** Rescan opens the output again; its thread sleeps until a message
  comes, and closing it never freezes the window (half a second at most).
- **A seek during a stall plays again while the window is hidden on native Wayland too (#874).**
- **macOS (#875):** a start from Finder opens only the file, not the last session first.
- **Space in a plug-in's text box (#870):** the caret check asks about AudioCraft's own thread.
- **Tests and CI (#865-#869):** the Linux start step installs every library the app checks;
  test folders start empty in every run; the sweep, the park count, the MIDI lights and the
  Python check are tested where they act; the three rare failures (#747, #748, #763) were tried
  again in full-suite order (no failure) and their messages now carry what a next failure needs.

Full test suite (`cargo test`, one thread): 96.7-114.9 s before, 93.4-98.2 s on a quiet machine (130.4 s once while other programs held the CPU at 39%; 1150 tests) after.

### Changed
- Cleanup with no change in behaviour or sound (cleanup-c8 H1-H16; render hashes the same as
  1.0.2's). Removed or merged: filler lines and a dead icon (`Icon::Menu`), leftover test
  prints and locals, the lower-case extension (7 copies, `library::ext_lower`), the dialogs the
  commands and the menus both opened (`commands::opening_dialog`, about 90 lines), the
  one-track ripple cut (`ripple_cut_track`), the compressor graph (`compressor_graph`), the
  keyframe insert on a clip's line (`insert_line_key`), and in the tests the hand-built key
  events, the keyframe lookup (15 copies, `key_spot`), the one-off guards (`OnDrop`, 10), the
  accessibility tree reads (`accesskit_nodes`, `ak_rect`), hand-walked shapes, the rack-window,
  relink, WAV and playing-file setups. In the files the fixes touched: the pointer test the two
  catch-ups wrote twice, and the process-wide park counter.

## 1.0.2 (2026-12-24)

### Fixed
Fix run, cycle 1 of 4 after 1.0: the whole issues list (ISSUES(23).md) worked through; #380 and
#667 left as they are. Each fix has a test that fails without it.
- **One slider drag in a Rack Effect window is one Undo step (#859)**, also when the button is
  let go in the same frame as the last move (it made two; `--stress` C1 listed the Loudness
  Meter). Track EQ drags were checked: they stay one step. `--stress` C1 shows no problem now (Undo restores every change).
- **A seek during a stall plays again while the window is minimized or covered (#860).**
- **Linux (#861):** a real-time request that timed out but was granted all the same is put back
  (or kept tracked and resting).
- **MIDI Out (#345):** a new MIDI In choice or a rescan keeps the open output, and an output
  closes its port before another opens it (Windows: "could not be opened").
- **Space in a plug-in's own text box (#363):** goes to the plug-in when its window shows a text
  caret.
- **macOS (#164, #624):** files Finder hands over (Open With, the Dock icon, a launch from
  Finder) are taken and opened; Finder offers AudioCraft for files once that has been tried on a
  Mac.
- **Tests (#857, #858, #338, #747, #748, #763):** the last holes from 1.0.1 closed (the licence
  check tells a broken generator from no Python; the reserve, console line and park checks fail
  when undone); the four rare test failures got their likely causes fixed: test folders and
  test settings named by a process id Windows reuses now start empty, and the egui warning test
  sets what it depends on. Each was run 30 times under load first (none failed).
- **Checks on real machines (#327-#332, #339, #680):** CI now starts the built app once on macOS
  and on Linux (a virtual display) and keeps the picture; Send Test Note is tested with a
  stand-in MIDI output; each issue says what only a real machine can still check.

Full test suite (`cargo test`, one thread): 96.4 s before, 94.2 s (1141 tests; well under the 120 s limit) after.

### Changed
- Cleanup with no change in behaviour or sound (render hashes the same as 1.0.1's). In the
  files the fixes touched: the frame's engine catch-up shared with the hidden-window one
  (`App::engine_catch_up`), the MIDI output's port behind a sink (`MidiOut::with_sink`), the
  drop-queue test guard written four times (`DropsFull`), the Python check written twice
  (`python_runs`), and a long test type named (`Sent`).

## 1.0.1 (2026-12-24)

### Fixed
Fix run, cycle 1 of 4 after 1.0 (ISSUES #855-#857), each with a test that fails without it.
- **Linux (#855):** a worker that couldn't be put back after a voided grant stops the
  real-time requests for the session and gets its time limit back, and an overrun just before a
  request voids it.
- **A seek with the window minimized after a session change (#856)** waits for the window to
  update the effect chains, instead of playing through the old ones.
- **Tests and guards (#857):** the waker's flush waits for the track workers; room for 32 mixes
  is kept for a full effect dropper, and any growth on the audio thread is said in the console;
  the licence test is skipped with a message on a machine without Python.

Full test suite (`cargo test`, one thread): 91.0-99.6 s before, 91.4-93.4 s (seven new tests; still well under the 120 s limit) after.

### Changed
- Cleanup with no change in behaviour or sound (cleanup-c7 G1-G23; the sound checked
  bit-exact by hashing long renders before and after). Removed or merged: a doc glued to the
  wrong function, redundant local imports (12), a dead test variable, the file-name chain (21
  copies, now `library::file_name_of`), the editor canvas hand-over (4, now
  `host_editor_canvas`), the dock's region list (4, now `every_region`) and a test-only copy of
  `find_panel`, the instance listener's test forwarder `serve` and three hand-built test
  servers, local names for the theme's toggles, and the tests' tone-file (16), key-press (27),
  render-loop, uneven-block and noise, drag, tool-click, assistant-harness, sesx-question,
  video-fixture, rack-window, undo-only-clip, saved-session, retype and Preferences copies; one
  effect-finiteness test folded into its low-rate twin (now also at 48 kHz). In the files the
  fixes touched: `Rest::parked` (into `Rest::park`) and the room for `retired` written twice.

## 1.0.0 (2026-12-23)

AudioCraft is declared ready: the first stable version. No code changes from 0.38.7.
- Released after the review cycles of 2026-12-22 and 2026-12-23: every fix of 0.38.1-0.38.7 was
  proven by a separate validation (each test fails with its fix undone), and the final review of
  0.38.7 found nothing release-blocking. The four platforms (Windows, Linux, macOS arm64 and
  macOS Intel) build and pass the tests on CI.
- 21 issues stay open in `ISSUES(21).md`, none High: one Medium and 20 Low, among them checks
  still to make on real hardware and on macOS (#164, #327-#332, #339, #345, #363, #624, #680),
  #667 (needs craft-libs), #380 (waits for the person's decision), four test failures not
  reproduced (#338, #747, #748, #763) and #855-#857 from the final review.
- From now on the version is `MAJOR.MINOR.PATCH` (see above).

## 0.38.7 (2026-12-23)

### Fixed
Fix run, cycle 2 of 2 (ISSUES #850-#854), each with a test that fails without it.
- **Linux: a worker that overruns is really put back in the normal class (#850).** The demotion
  keeps the reset-on-fork flag rtkit grants (without it the system always refused, and the
  worker was killed at the hard limit); the pause after a refusal or a demotion now ends (its
  clock never started); a worker granted just as another overran is put back at once; and a
  refused demotion stops the requests for the session.
- **A mix held for late workers goes once they finish (#851)**, also after playback ended and
  the session closed (it stayed until the next Play or edit).
- **A seek during a stall plays again with the window minimized (#852):** the waker makes the
  owed flush, not only the window's next frame.
- **A full drop queue no longer grows memory on the audio thread (#853)**, except as a last
  resort that keeps a late block's mix alive (the queue full over many late blocks with no
  window frame in between).
- **Tests (#854):** four tests now fail when what they check is undone (#847's window, #840 on
  machines with many cores, #848's exit, the licence check).

Full test suite (`cargo test`, one thread): 90.2 s before, 93.0-98.4 s (the eight new and five stronger tests add about 1.7 s; the rest varies from run to run; still well under the 120 s limit) after.

### Changed
- Cleanup with no change in behaviour or sound (cleanup-c6 F1-F20; the sound checked bit-exact
  by hashing long renders before and after). Removed or merged: a doc on the wrong function
  (`retune`), the `default_eq_bands` forwarder, dead test locals (six), the Revert job's copied
  fields and `with_answer`, a copy of `forget_track_windows`, a copy of `with_contrast` in the
  theme's brightness, the MCP finite-number argument (9 copies, now `number`) and rack-slot
  checks (`mcp_rack_slot`), `fx_ui::label` (now `muted_cell`), a muted note and a modifier read
  written out, three more "finite or a default" clamps (`fit_or`, now inlined), the device-range
  filter (`usable_at`), the generators' target note, long `std::` paths in three files, the
  tests' temporary-folder helpers (`test_dir`, `fresh_test_dir`), MCP HTTP, effect-allocation,
  relink-wait, rack-file, wheel and stress-lookup copies. rtkit's rules moved out of the
  Linux-only code (with `rttime_limits` from session.rs) so the tests build them.

## 0.38.6 (2026-12-23)

### Fixed
Fix run, cycle 1 of 2 (ISSUES #844-#849), each with a test that fails without it.
- **A source change while track workers are late frees nothing they read (#845):** the mix a
  late block's workers read stays held until they finish, whatever plays meanwhile (a crash).
- **Linux: a second overrun no longer gets the app killed (#844).** The real-time time limit is
  set again before every grant (a first SIGXCPU had lifted it), the thread that overran is put
  back in the normal class too, the workers wait 30 s after a refusal or a demotion before asking
  again, at most four workers a pool ask, and the D-Bus call gives up after half a second.
- **A driver reporting seconds of latency no longer holds the audio callback (#846):** the
  workers are waited for at most 50 ms (or four blocks).
- **A seek or Play-from during a stall (#847)** waits, silent, for the flush it owes instead of
  playing the new place through the old effect tails and cutting in with a second pre-roll.
- **Tests (#848):** the holes left from #843 have tests, three timing-fragile tests no longer
  depend on margins, and a full drop queue keeps a mix for later instead of freeing it in the
  audio callback.
- **The full test suite is faster (#849):** 88.8-89.8 s instead of 121.5 s (`cargo test`, one
  thread), with no test weakened: the settle limit and the lost-answer and "automation held"
  timers are 150 ms in the tests and the waits derive from them, the command sweeps close what
  each command opened instead of building a new window, the licence test checks the generator
  instead of running it, and fixed sleeps became the checks they stood for.

### Changed
- Cleanup with no change in behaviour or sound (cleanup-c5 E1-E23; the sound checked bit-exact
  against 0.38.5). Removed or merged: a stale comment and dead code in the allocation counter;
  the forwarders `PlayStream::start`, `imports::start_gated` and a second state read in
  `plugins::close`; `Shared::set_source` (it only set the field); the copies of the MCP name
  check, index arguments (13) and "one request or a batch" (3); the muted-text helpers (one
  each); the four "cancelled" texts (one `audio::CANCELLED`); `fit_or` for 11 "finite or a
  default" clamps; `clip_file_ids` (11 copies), `Session::mix_range` (3),
  `App::end_effect_preview` (3), `library::stem_or` (19), `theme::with_tip` (3), the Ctrl/Cmd and
  track-pick checks, the Graphic Equalizer menu arms, `dsp::drop_answer_later` (18),
  `dsp::band_filters` and `Chain::same_plugin`; long `std::` paths; and the tests' video fixture,
  tone, builder, loop-pass and export-wait copies. Also a four-slash comment, a no-op import, a
  function built on Linux for nothing, and the clippy warnings the merge left.

## 0.38.5 (2026-12-23)

### Fixed
Fix run, cycle 5 (ISSUES #837-#843, and the parts of #799, #807, #831 and #836 they finish), each
with a test that fails without it.
- **Linux: the app is never ended for running late (#837).** Real-time priority for the track
  workers now comes from a small rtkit helper on zbus (no D-Bus library linked, nothing new to
  install to build or run): a worker that runs past the system's limit is put back in the normal
  class instead of the app being killed, and busy workers rest briefly now and then.
- **A stalled track worker freezes nothing (#838):** the interface never waits for late workers;
  Play and a new position during a stall happen at once, and the flush or sync they kept off is
  made once they finish.
- **Small device buffers (#839):** the track workers get the time the device really has before
  it plays a block, so a worker's short delay no longer silences blocks the device would have
  absorbed.
- **Play with a latent effect at small buffers always starts (#840).**
- **The mix late workers read is always the one kept alive (#841).**
- **Rack Effect windows (#842):** a graph drag after typing in a field is a step of its own.
- **Tests (#843)** no longer depend on fixed milliseconds; Apply Effects Rack refused for any
  reason says so; at exit late workers are waited for so plug-ins close properly.

### Changed
- Cleanup with no change in behaviour or sound: misplaced docs and "late" wording, one
  test-only counter kept out of release builds, an unused argument, shorter atomic and time
  names in the pool code, `Chain::build` from `Chain::default`, one place for a pool block's
  bookkeeping, `live_chain` and the cache's free check, picked-clip edits
  (`App::each_picked_clip`), the name dialogs, the bit-depth list, the "first time this playback"
  rule, the scratch buffers lent in `render_mix`, and the tests' hold, warm-up, timing, playback,
  effect, key and buffer helpers.

## 0.38.4 (2026-12-23)

### Fixed
Fix run, cycle 4 (ISSUES #830-#836, and the parts of #799, #807, #821 and #823 they finish), each
with a test that fails without it.
- **A late track worker during the start of playback (#830):** the mix it reads stays alive (an
  edit could free it under the worker), the read-ahead waits for it, and every change of what
  plays waits for late workers first.
- **Linux (#831):** the track workers ask the desktop's rtkit for real-time priority when they
  may not take it themselves (the program now needs `libdbus-1.so.3`, on every desktop; building
  needs the D-Bus development package). Every guard against late workers has a test.
- **A worker that never comes back freezes nothing (#832):** the interface waits for late
  workers a second at most, and the frame's reserve top-up never waits under the engine's lock.
- **A track that fails every block (#833)** is tried once, plays silent until the session
  changes, and is told once by the interface; worker panics print nothing.
- **Dropouts are timed from the start of the audio callback (#834).**
- **Apply Effects Rack while a file loads (#835)** waits ("Wait until the file has loaded")
  instead of emptying the rack with no Undo; the button is greyed out meanwhile.
- **Typing in a Rack Effect window (#836):** a click in the field keeps one step, and a number
  typed before a drag is a step of its own.

### Changed
- Cleanup with no change in behaviour or sound: unused bindings and arguments, the dead window
  flags, a misplaced doc comment, the stress run's throwaway recording buffer (`RecBuf::ahead_chunks`),
  `Clip::new`, `App::set_session`, the Open Session tail, Delete and Ripple Delete
  (`Session::picked_clip_ids`), `App::exec_or_status`, `App::open_audio_paths`, the loop wrap
  (`loop_time`), the shared graph colours and the video length limit, the bit-rate save, the
  effect graphs' ticks and modulation graph, the New dialogs' footer, the menu entries and the
  Ripple Delete submenu, the fade on a missed output block, `ChainCache::live_synced`, and the
  tests' folder, tone, take, wait, pointer and effect helpers.

## 0.38.3 (2026-12-23)

### Fixed
Fix run, cycle 3 (ISSUES #820-#829, and the parts of #765, #781, #799, #803, #805, #807, #811,
#814, #817 and #818 they finish), each with a test that fails without it.
- **A failing track no longer freezes the app (#820):** a track whose effects or clips fail on
  the live pool plays silent and the console says so once; the block, and the app, go on.
- **A late track worker costs silent blocks, not a stalled output (#821):** the audio thread
  waits for the workers only until the block's time is up; past that the block is silence and counted
  as a dropout, and the next blocks stay silent until the workers finish. Changes from the
  interface wait for them first.
- **Adding a track while playing no longer drops blocks (#822):** the track pool no longer waits
  for its workers to start.
- **Dropouts (#823):** measured from the start of the audio callback; the count starts again with
  each playback (the CPU readout no longer stays amber after one), and the console says it once
  per playback.
- **Rack Effect windows (#828):** a number typed into a field ("12" and Enter) is one Undo step,
  made when the field is left.
- **Apply Effects Rack (#829)** is one Undo step: one Undo gives the original audio with the
  effect back in the rack, not the processed audio with the effect on it again.
- **Allocation checks (#824):** a dropped pool's ending workers no longer count as audio workers.
- Tests for #825, #826 and #827.

### Changed
- The stress run's B2 asks for blocks at a sound card's pace and tells the blocks the track
  workers made late (silent), which would otherwise flatter its timing.
- Cleanup with no change in behaviour or sound: the effects dropdowns through `cmenu::dropdown`,
  the Telephone and Podcast Voice favourites from the rack's presets, the session's rate and
  narrowest view, clip hit rectangles and pan text in the Multitrack view, one snap-target
  function, the pitch and spectrogram colour ramps, the FFT size list, the sticky snap, the
  Shift 8-direction lock (`keys::shift_snap`), the playhead and marker flags
  (`theme::paint_playhead`, `paint_marker_flag`), the clip fade views and shading, the pitch
  detectors' YIN pick and the phase shifter's hop, the spectral brush's falloff, the import and
  relink workers' decode (`imports::prepare`), the console lock helper in more places, and the
  tests' clip, frame and painted-text helpers.

## 0.38.2 (2026-12-22)

### Fixed
Fix run, cycle 2 (ISSUES #806-#819, and the parts of #694, #765, #768, #781, #784, #789,
#799-#801, #803 and #805 they finish), each with a test that fails without it.
- **Track workers (#806, #807, #808):** the live pool's workers make their buffers before
  playback and count with the audio thread in the allocation checks; they ask for the audio
  thread's urgency on Linux and macOS too; the audio thread's wait for them gives the processor
  away after a short spin, and a block they made late is counted as a dropout (shown in the CPU
  readout's tip and the console). Test switches reach the workers.
- **Rack Effect window edits (#811):** each is its own Undo step even while the window has the
  keyboard focus, and before any audio edit made after it.
- **Long rooms (#817):** several Convolution Reverbs no longer do their heavy work in the same
  block; each works at its own place in the block (the sound is unchanged, bit for bit).
- **Video (#816):** a decode running when a video is imported again no longer brings the old
  render's paused frame back.
- **The window (#815):** it counts as open only once its first frame was shown, so a driver that
  fails at the first frame gets the right message.
- **Overviews (#818):** with peak files off, an opened file is no longer read once more for the
  cache's stamp.
- **The lane picker (#813)** no longer walks the effects' settings every frame.
- Tests for #809, #810, #812, #814 and #819, and #804's test with a margin on CI.

### Changed
- Cleanup with no change in behaviour or sound: the dropdown lists of effects and Preferences
  through `fx_ui::pick_index`/`pick`, one poison-tolerant lock helper, the console's clock for
  the BWF and MCP times, shared colours, the clip header height and body in the Multitrack
  view, `App::active_selection`, `mcp::tool_call`, the export's AAC block step, the convolver's
  transform pairs, the test harness's frame pass, misplaced doc comments and whitespace.

## 0.38.1 (2026-12-22)

### Fixed
A fix run over the open and part-fixed issues (ISSUES #461, #694, #695, #701, #765-#769,
#781-#794, #805), each with a test that fails without it.
- **Automation no longer freezes when a rebuild answer and its reserve copy are both lost
  (#781):** the interface refills the reserve each frame while playing.
- **The overview cache sees a rewrite of a file's middle (#783):** the file is fingerprinted
  whole (or by blocks spread through a large one), not only by its ends.
- **Files handed over while AudioCraft closes:** a long list goes to several new starts; a start
  that can't be spawned leaves a note naming the files (#787); the new start no longer shares the
  closing program's output (#788); #785's test no longer races.
- **An error after the window opened** is told as such, not as the window failing to open
  (#789).
- **Linux: a hung network mount no longer blanks the free-space readout of local folders beside
  it** (#786): folders are grouped by their mount point.
- **Videos:** importing a video again (re-rendered in place) shows its new paused frame (#784);
  Convert Preview after saving or closing the video's sound no longer imports the sound a second
  time (#782); the sound comes from the same track the video's picture choice picks, at full
  length (#790).
- **Panel commands:** clicking a tab makes that panel current (#791); a closed panel is not
  brought back (#792); a click in the editor makes it current again, so Maximize reaches it (#793);
  Move Panel to the Next Group says why it can't (#794).
- **Convolution Reverb's long rooms spread their tail's work over the block after it (#805):** no
  more spike every 32nd block; the sound is the same (checked against direct convolution).

### Notes
- #667 (min/max-only overviews) needs craft-libs; #338, #747, #748 and #763 could not be
  reproduced (repeat runs and the CI logs); each has a dated note in the issues list.

## 0.38.0 (2026-12-22)

### Changed
- **craft-libs moved to main `2c4ea92c`** (2026-12-22; it was `d3625865`, 2026-12-13), with the
  storytold egui fork at `3825167f` (winit stays at `60d49bec`). `vendor/craft-libs` is the new
  commit whole and `vendor/crates` was vendored again (five crates added, none removed), so
  `cargo build --offline --locked` works as before. Nothing in AudioCraft's own code needed
  changing to compile.
- AudioCraft's colours for the craft windows use craft-theme's new names for the accent and its
  ink (`accent.indicator`, `text.on_accent_indicator`); with the old names the new craft-theme
  refused the whole theme and those windows would have lost AudioCraft's colours.
- Look and sound are unchanged: the six main screenshots differ only by 1 pixel in the menu bar
  and in the status bar's live readouts; every audio test passes unchanged, and
  `audiocraft --stress` reports the same results. Details in `docs/CRAFT-LIBS.md`
  ("Update to 2c4ea92c").

## 0.37.1 (2026-12-22)

### Fixed
The findings of the 0.37.0 stress test (ISSUES #796 to #804), each with a test that fails
without it; `audiocraft --stress` now reports no problem.
- **Several input devices no longer lose blocks waiting on each other (#796):** each device's
  callback keeps a block that finds the engine busy in a ring of its own (half a second) and
  hands it to the take, in order, with its next block.
- **Extra input devices follow the main device's clock (#797):** each device's rate is measured
  against the arrival of its blocks while recording, and at Stop an extra device that drifted
  is resampled to the main clock (±100 ppm over 10 s: 0 frames off at the end; it was 192).
- **Recording near the memory limit (#798):** the status bar shows how long the free memory lets
  the take go on, a warning comes at 5 minutes left, and the take stops and is kept before the
  memory runs out; a take too large to open at Stop is saved to the recordings folder instead
  of ending the program.
- **Live playback renders tracks in parallel (#799):** a pool of real-time workers renders the
  tracks beside the audio thread (64 tracks × 10 effects at 192 kHz: 1.3 ms of a 2.7 ms block;
  it was 9.6 ms). What the audio thread frees goes to a thread of its own.
- **No allocations on the audio thread with lanes moving (#800):** one rebuild request out at a
  time per effect; the FFT Filter and Automatic Phase Correction keep their processors when only
  their settings move.
- **Automated delay times glide (#801):** Delay, Echo, Analog Delay, Chorus, Flanger, the reverbs'
  pre-delay and the Center Channel Extractor move smoothly instead of clicking every block.
- **Lanes that can't be applied are shown (#802):** the lane picker marks them with the reason,
  playback names them in the status line, and an effect whose rebuilds are refused for a second
  is reported.
- **Undo takes back a Rack Effect window edit (#803)** in the Waveform editor; Redo restores it.
- **High-resolution video keeps up with the sound (#804):** a decoder slower than real time skips
  to the picture due (1080p DNxHR: 76 ms behind at the median; it was 1.1 s).

### Changed
- `audiocraft --stress`: its simulated input devices keep their stated clocks exactly, and its
  click and lane rows measure what the app now does. New finding: ISSUES #805 (Convolution Reverb
  does a long impulse's work in one block of 32).

## 0.37.0 (2026-12-21)

### Added
- **`audiocraft --stress [OUT]`**: a stress test with no sound card. Recording: 64 microphones at
  192 kHz in 32-bit float through the very code the input callbacks run (simulated devices at
  32- and 64-frame buffers, a coded signal on every channel, every callback timed and checked for
  allocations), a stalled interface, a missing pool helper, three devices on their own clocks, a
  long take, and saving it (WAV past 4 GB as RF64, the integer WAVs, AIFF, FLAC, MP3, AAC) read
  back bit-exact. Effects: every built-in effect's cost, a 64-track 192 kHz session with ten
  effects a track playing live, every automatable setting moved each block and in jumps, changes
  that can't be applied, and the effect rebuild path under load. The interface: every effect
  panel driven while the sound plays, with Undo and Redo, and video playback while scrubbing,
  seeking and changing speed. It prints a table and writes `OUT.md` and `OUT.tsv`; a short version
  of each part runs with the tests. Its findings are ISSUES #796 to #804.

### Changed
- The input devices' callback work, the start of a take and its pool helper are functions of
  their own (the stress test drives them); nothing changes in what they do.

## 0.36.68 (2026-12-21)

### Fixed
- **Tests**: a video's sample tables and picture times are checked against the free memory in tests too (ISSUES #691), and going back in the Media Browser before a listing arrives is tested (ISSUES #774); a video too short of memory for its rate estimate still knows its picture size.

## 0.36.67 (2026-12-21)

### Fixed
- **Tests**: the decoder size-cap test passes on Linux and macOS too: its stand-in decoder no longer dies when the probe stops reading (ISSUES #795).

## 0.36.66 (2026-12-21)

### Fixed
- **Importing a video that states an enormous number of samples** no longer risks ending AudioCraft for lack of memory: its sound packets are read one by one, and the room for its tables is asked for first (ISSUES #691).

## 0.36.65 (2026-12-21)

### Fixed
- **Panel menu**: its docking items (Undock, Undock Group, Move to the Next Group, Float, Dock, Close, Close Others, Maximize) are commands too, in the Command Palette and for assistants, acting on the panel last clicked in; the ` key maximizes the panel's group as the menu says (ISSUES #461).

## 0.36.64 (2026-12-21)

### Fixed
- **MP3 export**: the information frame at the start follows LAME's full layout, with its checksums, so players that look for the encoder delay at LAME's usual place also play the file gaplessly (ISSUES #659).

## 0.36.63 (2026-12-21)

### Fixed
- **Videos with more than one picture track**: the preview shows, and Export Video with Mix copies, the same one, skipping a disabled track such as chapter pictures (ISSUES #701).

## 0.36.62 (2026-12-21)

### Fixed
- **Opening a file while AudioCraft runs** (Windows): only the AudioCraft that proved itself may come to the front, never a program that took a crashed one's process number (ISSUES #509).
- **Building packages**: the packaging scripts write into `target/dist/` (ISSUES #726), and the tests also run on Windows before a release (ISSUES #589).

## 0.36.61 (2026-12-21)

### Fixed
- **Opening files by double-click while AudioCraft closes**: a file handed over in the last moments is either refused (the new start opens it) or opened in a new AudioCraft, never lost (ISSUES #767).
- **When AudioCraft's window can't open** (a broken graphics driver), a message box and a note in the settings folder say so and name the files that were not opened (ISSUES #768).
- **Free disk space readout**: one network server that stops answering no longer blanks the readout for every other drive (ISSUES #769).
- **Relink Media** never starts browsing or searching in a folder on a server only the session file names (ISSUES #773).

## 0.36.60 (2026-12-21)

### Fixed
- **Generate Speech**: Stop (or closing the window) while a preview is being spoken no longer lets it play when it is ready (ISSUES #772).
- **Media Browser**: going back to a folder after opening one that couldn't be read lists it again instead of showing it empty (ISSUES #774).
- **Multitrack**: clip headers with long names no longer copy the whole name cache on every repaint (ISSUES #775).

## 0.36.59 (2026-12-21)

### Fixed
- **Tests**: the relink race test makes the older import land last every run; the effect-rebuild tests each use their own builder and no longer allocate while taking answers; the golden-file switch test changes no environment; the sweep of old test folders no longer keeps another run's folder whose number contains this run's (ISSUES #776, #777, #779, #780).

## 0.36.58 (2026-12-21)

### Fixed
- **Command line**: `--bench` followed by another option (`--demo`, `-V`) never takes it as its output name; the options are read in one place the tests check (ISSUES #435, #719).

## 0.36.57 (2026-12-21)

### Fixed
- **M4A exports** carry their tags where iTunes, TagLib and most players look (iTunes items), now including the Track number; long tag values are no longer cut (ISSUES #649).

## 0.36.56 (2026-12-21)

### Fixed
- **Tests**: the save-format half of Revert to Saved's "edited meanwhile" check, the decoder version probe's size cap, the Graphic Phase Shifter's range switch, the preferences and workspaces loading, the speed benchmark's file names and Close Unused Media's undo-step files are now each tested where AudioCraft uses them (ISSUES #737, #771, #510, #536, #562, #566, #604, #619).

## 0.36.55 (2026-12-21)

### Fixed
- **Automated review on GitHub**: the fix list cut to fit its issue now points to the whole list,
  uploaded with the run, and no longer shows empty sections after the cut (ISSUES #583).

## 0.36.54 (2026-12-21)

### Fixed
- **Importing a video** whose picture track decodes without ever giving a picture (for example
  frames that are never shown) no longer keeps the import busy reading the whole file: it gives
  up after 256 packets without a picture (ISSUES #692).

## 0.36.53 (2026-12-21)

### Fixed
- **Tests**: a new test checks that the still frame under a stopped playhead comes from a video
  re-rendered in place, not from the old file's index (ISSUES #694; the behaviour itself was
  fixed in 0.36.4).

## 0.36.52 (2026-12-21)

### Fixed
- **Convert Preview to Rec.709** pressed while a video is still importing, before its sound has
  arrived, no longer loses the sound: the import starts again with the conversion and brings
  the sound to the Files panel (ISSUES #695).

## 0.36.51 (2026-12-21)

### Fixed
- **Converter: downloading FFmpeg** stops as soon as the download grows past the build's
  published size, also with older curl versions (Ubuntu 22.04, Debian 12) that don't cap a
  download without a stated length; nothing is installed and the part downloaded is removed
  (ISSUES #677).

## 0.36.51 (2026-12-21)

### Fixed
- **Downloading FFmpeg for the converter** stops as soon as the download grows past the build's
  published size, also on systems with an older curl (Ubuntu 22.04, Debian 12), and installs
  nothing (ISSUES #677).

## 0.36.50 (2026-12-21)

### Fixed
- **Export Video with Mix** refuses a target that is the source video under another name on the
  disk (a hard link, a mapped drive, a short 8.3 name), including its half-written file, so the
  export can't write over the video it reads (ISSUES #764).

## 0.36.49 (2026-12-21)

### Fixed
- **Media cache**: a file rewritten at the same length while it opened, within one tick of its
  change time (as on FAT32, exFAT or some network shares), no longer keeps the old waveform for
  later opens; nothing is saved when the file's change time can't be read (ISSUES #766).
- **Tests**: the effect-rebuild tests use a builder of their own and a longer time limit, so
  other tests running at the same time or a slow moment can't make them fail (ISSUES #778).

## 0.36.48 (2026-12-21)

### Fixed
- **Automating an EQ or curve effect during playback**: after a second lost rebuild (for example
  two scrubs while it plays) the effect no longer stays stuck at its old settings for the rest of
  playback; its spare copy is now refilled in the background (ISSUES #765).

## 0.36.47 (2026-12-21)

### Fixed
- **Revert to Saved** is dropped, with a note on the status line, when the file is saved, saved
  under another name, given a marker or a different save format while the saved file is read, so
  a later Save can no longer overwrite your edits with the old audio (ISSUES #770, #771).

## 0.36.46 (2026-12-21)

### Fixed
- **Editing a file with many channels**: its waveform overview is rebuilt in parts on all the
  processor's cores instead of one long pass on one, so the window waits much less after each
  edit (ISSUES #660).

## 0.36.45 (2026-12-21)

### Fixed
- **Export Video with Mix** mixes the session in the background with its progress window, so a
  long session no longer freezes AudioCraft before the export starts (ISSUES #631).

## 0.36.44 (2026-12-21)

### Fixed
- **Revert to Saved** reads the saved file in the background, so a long file no longer freezes
  the window; an edit made while it reads is kept and the revert dropped (ISSUES #412).

## 0.36.43 (2026-12-21)

### Fixed
- **Dragging the only panel of a floating group onto another floating group** joins that group
  instead of sending the panel back to its default place (ISSUES #446).
- **A file rewritten while it was opening** no longer keeps the old waveform for later opens
  (#653).

## 0.36.42 (2026-12-21)

### Fixed
- Two relink race tests wait until the stale import has really come back before checking
  (ISSUES #440), and a test now shows a file at another file's old memory address gets its own
  spectrogram and pitch analysis (#557).

## 0.36.41 (2026-12-21)

### Fixed
- **Rack Effect windows** of effects without meters (a Convolution Reverb, say) no longer copy
  the effect and lock the audio engine on every frame (ISSUES #364).

## 0.36.40 (2026-12-21)

### Fixed
- **A Multitrack view with many clips** no longer lays every long clip name out several times on
  each repaint: a shortened name is remembered for its width (ISSUES #479).

## 0.36.39 (2026-12-21)

### Fixed
- **The Media Browser** reads folders in the background (no frozen window on an offline
  network folder), and a folder that can't be read says so with Retry instead of looking empty
  for good (ISSUES #431).
- **Copy to New, Save Selection As and an assistant's Copy** no longer replace what you copied
  in another program; your own Copy and Cut still leave AudioCraft's note there (#617).
- The installer's uninstall test now checks a file outside the install folder is left alone (#585).

## 0.36.38 (2026-12-21)

### Fixed
- **Updating AudioCraft on Windows** no longer leaves empty folders behind from files a new
  version stopped shipping (an empty vendor\ffmpeg; ISSUES #715).
- The packaging check also finds files the build scripts reach by joining path parts, and the
  tools/ and installer/ folders (#717, the rest of #444).

## 0.36.37 (2026-12-21)

### Fixed
- More test housekeeping: tests wait for background work up to a shared deadline instead of a
  fixed count (ISSUES #464), the plug-in host test puts the host's folders back (#468), and the
  environment-variable guard no longer empties PATH for other tests running beside it (#467).

## 0.36.36 (2026-12-21)

### Fixed
- Test housekeeping: folders left by failed tests are cleaned up by the next run (ISSUES #466),
  and tests no longer throw away each other's effect builds, wait a fixed time, or leave changed
  shortcuts behind (#623).

## 0.36.35 (2026-12-21)

### Fixed
- **Opening a file while AudioCraft runs**: a program answering one byte at a time on the
  recorded port can no longer hold the new start for minutes (ISSUES #675), and a file
  double-clicked while AudioCraft is closing opens in a new window instead of being lost (#506).

## 0.36.34 (2026-12-21)

### Fixed
- **Relink Media's Locate...** no longer connects to another computer named in a session just
  to choose where its file dialog starts (ISSUES #515).
- **When AudioCraft's window can't open**, its hand-over record is removed and any files another
  start handed to it meanwhile are named instead of being lost without a word (#346).

## 0.36.33 (2026-12-21)

### Fixed
- **The status bar's free disk space** comes back for other folders after a network folder has
  stopped answering for a while, instead of staying blank for the rest of the session (ISSUES #757).

## 0.36.32 (2026-12-21)

### Fixed
- Four tests got back checks they had lost: a deleted track's clip area and automation lane in
  the frame it goes, the generic effect window and the selected slot after an effect is dragged,
  envelopes that must not drift in an out-and-back trim, and idle frames and the snap popover
  with Preferences open (ISSUES #759, #760, #761, #762).

## 0.36.31 (2026-12-20)

### Fixed
- Three tests made stricter: the converter's run count is checked to go back down after a run
  (and is no longer upset by other tests running at once), the video sound cap test checks the
  capped reader really ran, and the export test also names the source under other spellings
  (ISSUES #751, #752, #753).

## 0.36.30 (2026-12-20)

### Fixed
- **The assistant's list of what changed** no longer reports a Multitrack edit when the session
  was only touched (ISSUES #750).
- **Generate Speech**: Stop Preview and closing the window also stop the previews still waiting
  (#755), and pressing Add twice on the same text adds it once (#756).
- **Properties**: typing Source Offset or Duration for a clip whose media is still importing or
  offline keeps the typed value instead of cutting the clip to 10 ms (#758).

## 0.36.29 (2026-12-20)

### Fixed
- **A DeHummer with a huge Harmonics value** in a preset, the effect clipboard or a session file
  can no longer crash AudioCraft: it notches at most 10 harmonics, as its panel offers
  (ISSUES #754).
- **Automating an effect with lists (EQ bands, curves) at small buffer sizes** no longer freezes
  it while the effect builder is busy, and makes no copy on the audio thread (#749).

## 0.36.28 (2026-12-20)

### Fixed
- **Opening files in the AudioCraft already running** (a double-click while it is open): a
  hand-over that fails inside no longer blocks the later ones, a request with one unusable path
  is refused whole (the files open in the new start instead of one vanishing), and a listener
  that couldn't start leaves no record that would make every later start wait
  (ISSUES #382, #379, #381).
- **The settings folder** is never a relative folder taken from APPDATA or HOME, so the
  hand-over record with its token can't land in the working folder (#508).

## 0.36.27 (2026-12-20)

### Fixed
- **The assistant's list of what changed** no longer misses a Multitrack edit once the undo
  history is full and the edit has the same name as the one before (ISSUES #391).

## 0.36.26 (2026-12-20)

### Fixed
- **Automating an effect with lists (EQ bands, curves)** can no longer get stuck after scrubbing:
  a rebuild whose answer was lost is asked for again (ISSUES #593, the rest of #352).
- **On Windows, Delete and Insert with extra keys held** (Alt+Shift+Delete, Ctrl+Shift+Delete,
  Ctrl+Alt+Insert...) are those keys now: they no longer run Ripple Delete or Cut, and a
  shortcut set on them works (#618, the rest of #538).

## 0.36.25 (2026-12-20)

### Fixed
- **Delete Track from a track header's menu**: a click or a file drop in that same moment can
  no longer land on the next track (ISSUES #430).

## 0.36.24 (2026-12-20)

### Fixed
- **Generate Speech**: pressing Add or Preview while speech is still being made no longer
  changes what the running one does; each press is done in turn with its own text (ISSUES #629).

## 0.36.23 (2026-12-20)

### Fixed
- **The status bar's free disk space** comes back after a network folder stops answering (it
  is asked again after 10 seconds), and never shows another drive's free space after the
  current file's folder changes (ISSUES #561).

## 0.36.22 (2026-12-20)

### Fixed
- **A broken sample (infinite or not a number)** now shows full scale in the zoomed-out
  waveform, so the spot that stops a Save can be found (ISSUES #663).

## 0.36.21 (2026-12-20)

### Fixed
- **Looping with an effect that delays the sound on the Master**: a track's volume, pan and
  Mute automation after the loop's end no longer mutes or turns down the start of each repeat
  (ISSUES #483).

## 0.36.20 (2026-12-20)

### Fixed
- **Properties' clip fields**: a Start typed for a grouped clip moves the whole group, and
  Source Offset and Duration stop at the end of the clip's audio instead of leaving it silent
  past it (ISSUES #635).

## 0.36.19 (2026-12-20)

### Fixed
- **Converting to a much lower sample rate** no longer folds high sounds back into the audible
  range (48 to 8 kHz: a 6 kHz tone now ends 80 dB down instead of 31) (ISSUES #491).
- The assistant tools' handling of a left-out clip is tested on tracks, the Master and the file
  (#740), and a lost code comment is back (#741).

## 0.36.18 (2026-12-20)

### Fixed
- **Convert for Audition** (and splitting or trimming a curved envelope) never makes more than
  20,000 keyframes on one envelope: a long curved lane is thinned over its whole length, so the
  next open no longer has to thin it (ISSUES #599, the rest of #522).

## 0.36.17 (2026-12-20)

### Fixed
- **Notch Filter, DeHummer and Guitar Suite** no longer restart (dropping their sound) when an
  automated value moves a notch or a hum harmonic past the top of the file's range, or takes
  Guitar Suite's Compression to 0; the automation menu's warning about effects that restart now
  checks changed settings, not the same ones twice (ISSUES #528).

## 0.36.16 (2026-12-20)

### Fixed
- Two more fixes are tested where they are used: a video's sound decode stops at its claimed
  length (ISSUES #745, the rest of #689), and the Rack Effect window lists only the effect's own
  presets (#746, the rest of #703).

## 0.36.15 (2026-12-20)

### Fixed
- Thirteen more earlier fixes now have tests that run them where they are used: the Relink
  Media window, the FFT Filter curve, the Effects Rack's drag, Remove Effect and preset buttons,
  the Phase Shifter panel, loading settings and workspaces, the bench files, Close Unused Media
  and the converter's runs (ISSUES #737: #516, #529, #532, #533, #536, #562, #566, #604, #619,
  #678, #696, #699, #730). Each fails with its fix undone.

## 0.36.14 (2026-12-20)

### Fixed
- Ten earlier fixes now have tests that run them where they are used (the menu, the MCP server,
  the export, the renderer, the keyframe drag, the title bar, the download), each failing with
  its fix undone (ISSUES #737: #356, #373, #397, #409, #424, #432, #458, #501, #511, #544).
- The FFmpeg download's fetch is a step of its own, so the rest of the download can be tested
  without the internet.

## 0.36.13 (2026-12-20)

### Fixed
- **Trimming a grouped clip** keeps edits made during the drag (an assistant moving a clip of
  the group, a keyframe added during a right-edge trim) even once the undo history is full
  (ISSUES #738, #739); the drag is now tested as the mouse does it (#344, #733).
- **Preferences** stays open when an Escape belongs to a window over it, even while one of its
  own fields still has the focus (#742). While it is open, the settings file is written only by
  the window that changed something, with the confirmed settings (never Preferences' unconfirmed
  edits), and no longer on every frame of a track-header drag (#743, #744).

## 0.36.12 (2026-12-18)

### Fixed
- **Preferences** stays open with its changes when an Escape closes a window over it (the
  converter) or clears Help's search (ISSUES #731), and a setting changed elsewhere while it is
  open (the snap popover's boxes, the converter's choices) is kept instead of springing back;
  those saves no longer write Preferences' unconfirmed edits to disk (#732).
- **Trimming a grouped clip** no longer undoes other changes made during the drag (an
  assistant's gain change, an Undo) (#733).
- **AI assistant (MCP):** the Master's effects and automation take `clip: null` as left out
  (#735).
- **Convert Unsupported Files:** a converted copy keeps the bytes of a source name that isn't
  UTF-8 (#736).

### Issues list
- The five are marked Fixed in `ISSUES(131).md`, for a separate check to validate (the person's
  rule: the session that fixes an issue never moves it to `FIXED.md`).

## 0.36.11 (2026-12-17)

### Fixed
- **AI assistant (MCP) with Preferences open:** with MCP on and no access token yet (an older
  settings file), Preferences wiped the token the server had just made, so a new token was
  made and the server restarted every frame and every waiting request was refused. The token
  now stays (ISSUES #734, found while strengthening a test).

### Tests
- Fixes the 2026-12-17 mutation check left unproven now have tests that fail without them: a
  video's sound decode stops at its cap (#728, the rest of #689), the Rack Effect window's
  preset list (#729, #703) and the drag that moves its window (#730, #707).
- Four tests that could pass without their fix now check it (#465, #469, #470, #471); Save
  Selection As takes the tests' save-path hook.

### Issues list
- 11 issues fixed and verified, in `FIXED.md`. `ISSUES(82).md`.

## 0.36.10 (2026-12-17)

### Fixed
- **Trimming a grouped clip** out and back no longer leaves the group out of step when one clip
  stopped at the edge of its audio (ISSUES #344).
- **Opening a plug-in's Generic Controls** no longer nudges its values and marks the session
  changed (#531).
- **AI assistant (MCP):** automation of a plug-in setting uses the plug-in's own range, not 0 up
  to its current value (#494), and an unset `clip` or `to_track` sent as null is taken as left
  out again (#596).
- **Ogg/Theora videos** with repeated (empty) frames no longer seek onto them as if they were key
  frames (#693).
- Long envelopes with Spline Curves on no longer slow every frame (#632); on Linux and macOS,
  curl, tar and xdg-open from a folder others can write to are passed over (#674).

### Issues list
- 6 issues fixed and verified, in `FIXED.md`; #674 fixed (its test runs on Linux only). `ISSUES(83).md`.

## 0.36.9 (2026-12-17)

### Fixed
- **Effects with absurd settings** from a session or preset (a 1000 dB gain or makeup, a filter
  Q in the millions) are kept to safe values; they silenced every effect after them, or rang
  for ever (ISSUES #705, #706).
- **Convert Unsupported Files** copies an H.264 or HEVC picture as it is and converts only the
  sound, instead of encoding the picture again (hours for a long 4K file, and 10-bit became
  8-bit; #699); file names that aren't UTF-8 reach FFmpeg unchanged (#700).
- **The waveform** zoomed far out no longer shows a transient in the column beside its own
  (#662), and long multi-part waveforms draw with much less work (#661).
- **A docked Mixer panel's menu** can close, undock and move it again (#453).
- **A lasso along 0 Hz** on the linear spectral scale keeps its points (#565).
- Generate Speech starts espeak and flite from a system folder by their full path (#704).

### Tests
- The clip header test checks the name is drawn when zoomed out (#480).

### Issues list
- 10 issues fixed and verified, in `FIXED.md`. `ISSUES(89).md`.

## 0.36.8 (2026-12-17)

### Fixed
- **Export Video with Mix** says at once that it copies only MP4 and MOV pictures, before asking
  for a range or rendering the mix, and a name of another video type gets .mp4 or .mov added
  (ISSUES #697).
- **Convert Unsupported Files:** Cancel also stops FFmpeg's download while it unpacks (#511);
  two AudioCraft windows downloading at once no longer share files (#383); a new Convert waits
  for a run from a closed window to stop (#696).
- **The EQ graph** labels 60, 80 and 90 Hz again where they fit (#476), and a guide's name stays
  inside the graph (#477).
- **The Effects menu** shows the real shortcuts of Show Effects Rack and Auto Heal Selection,
  including ones you changed (#639).
- The Effect dialog no longer leaves a meter's readings behind for the next effect (#365).

### Tests
- The played fade's smoothing setting has a test (#665), two dropped checks are back (#682),
  and the packaging check counts a folder listed by its own files (#718).

### Issues list
- 11 issues fixed and verified, in `FIXED.md`. `ISSUES(99).md`.

## 0.36.7 (2026-12-16)

### Fixed
- **Export Video with Mix** no longer replaces an existing video unasked when you type a name
  without its extension and the added extension makes the name of a file that is there; it
  says so instead (ISSUES #636).
- **M4A exports** play exactly their length, to the sample (they were rounded to the
  millisecond; #656).
- **Convert Unsupported Files** shows FFmpeg's real reason for a failure even when its message
  holds a file name that isn't UTF-8, and no longer waits on or stores unlimited error output
  (#678).
- Reading a long AVI or MPEG video's sound asks for its memory once instead of growing it by
  doubling (#711).

### Tests
- Six tests that could not fail for what they guard now can (#712, #713, #714, #721, #722,
  #723), and misplaced code comments are back on their own functions (#666, #676).

### Issues list
- 11 issues fixed and verified, in `FIXED.md`; #713 fixed (its test runs on Linux only).
  `ISSUES(110).md`.

## 0.36.6 (2026-12-16)

### Fixed
- **MP3 exports** write the year in the year tag (TYER) and the day and month in TDAT, which
  strict players read; the full date in TYER was dropped by them (ISSUES #657).
- **M4A exports with a very long comment** (over 64 KB) are no longer written with a broken
  tag; the value is cut to what an M4A text tag holds (#658).
- **F4V videos** open in AudioCraft instead of being sent to the converter (#698).
- **Convert Unsupported Files** no longer offers the x86_64 FFmpeg build on ARM Linux (a
  Raspberry Pi), a download that couldn't run there (#680); a download whose progress can't
  be followed ends with a message instead of running on for ever (#673); a version check
  interrupted by a signal is read again instead of failing (#681).
- `--bench -V` prints the version instead of writing files named -V (#719, in part).
- An old preferences file with a damaged setting keeps its FFmpeg path (#724).
- Hardening: saving uneven channels and reading a free-format MP3 frame can't panic (#654,
  #664); the tests no longer empty your own media cache (#655); --help and dead code tidied
  (#708, #720, #725).

### Issues list
- 13 issues fixed and verified, in `FIXED.md`. `ISSUES(121).md`.

## 0.36.5 (2026-12-16)

### Issues list
- 17 issues verified and moved to `FIXED.md`: the fixes of #602, #604, #619 and #621, proven
  by tests that fail without them, and so the eleven issues whose last part they were (#353,
  #368, #416, #426, #449, #451, #487, #521, #527, #542, #556, #559). #609 (the Parametric EQ
  cutting values on open) no longer happens since its fields became craft-ui number fields; a
  test now guards it. `ISSUES(220).md`.

### Fixed (tests)
- The tests' private folders for stand-in programs are made where every folder above them
  passes AudioCraft's trust rules, so the decoder tests pass on Linux desktops whose default
  permissions leave folders group-writable, and no test changes the temporary folder's
  permissions any more (#679, to be checked on Linux).

## 0.36.4 (2026-12-16)

### Fixed: video
- **Export Video with Mix of a part that starts after the first second or so** showed the
  wrong picture, or none; the cut now starts on the right picture (ISSUES #683).
- **A portrait phone video exported with the mix** keeps its rotation instead of coming out
  sideways (#684).
- **Playing a large MPEG-TS, MKV/WebM or Ogg video** read the whole file again every few
  seconds and never showed a picture; a video is now opened once for playback and the frame
  under the stopped playhead (#688).
- **A damaged video** can no longer end AudioCraft or leave its import loading for ever if a
  decoder fails on it (#686; no decoder failed on 120 damaged test files).

### Fixed
- **Saving a large AIFF** needs about its own size in memory, not two to four times, and says
  so instead of ending AudioCraft when memory is short (#648).
- **A CraftLibs effect's Presets** offered the built-in effect of the same name (Phaser, Delay,
  Reverb...) and picking it replaced the effect; each now offers only its own default and
  presets (#703).

### Issues list
- The test suite takes about 96 s again (it had reached 127 s): the tests that run every
  command now close the tool windows each command leaves open (#645).
- 6 issues fixed and verified, in `FIXED.md`. `ISSUES(237).md`. #649 (iTunes tags in M4A)
  waits for CraftLibs' MP4 writer to write them.

## 0.36.3 (2026-12-15)

### Fixed: Convert Unsupported Files
- **A saved FFmpeg is checked before it runs**, as one you choose is: a file others can change,
  or a cut-off download named ffmpeg.exe, is refused and the window says why (ISSUES #668).
- **No more freezes while it looks for FFmpeg:** it is looked up and checked in the background,
  once when the window opens and after a download, a removal or a choice, not for every file
  offered nor every second (#669, #671).
- **Add Files and Add Folder** look through the files in the background, with a count and a
  Stop button; a folder of large videos no longer freezes AudioCraft (#687).
- **Cancel Converting** also stops FFmpeg's first question (which encoders it has), which had no
  time limit (#670).
- **Downloading FFmpeg on a slow line** is no longer cut off after an hour: the limit grows with
  the download's size (#672).
- The tests never look in your own data folder for a downloaded FFmpeg (#702).

### Fixed: video import
- **A video whose sound runs far past its claimed length** is decoded only up to that length
  and a margin, not to the end (#689).
- **Cancelling a video import** stops its sound decode at once for MP4, MOV, MKV, WebM and Ogg
  (#690).
- **A video claiming an absurd sound rate** is refused instead of asking for gigabytes of
  memory (#709).

### Issues list
- 10 issues fixed and verified, in `FIXED.md`. `ISSUES(243).md`.

## 0.36.2 (2026-12-15)

### Fixed
- **Saving more than two channels as MP3 or M4A** kept only channels 1 and 2 and counted as
  saved. M4A now keeps every channel (1 to 6, or 8); MP3, which holds two, and other counts
  are refused with a message before anything is written (ISSUES #646).
- **MP3 and AAC exports at rates their encoders don't take** (8 or 96 kHz MP3, 192 kHz AAC)
  failed after the whole render. They are resampled to the nearest rate the encoder takes,
  as before the move to CraftLibs (#650).
- **Saving to a .aac file** wrote an MP4 under that name; it writes raw AAC (ADTS) again (#652).
- **Mixing 5.1 or 7.1 down to stereo** (Convert Sample Type) kept only the front left and
  right; the centre and the surrounds are now mixed in, the LFE left out (#727).
- **The waveform cache** no longer rewrites files it can never read back (stereo past about an
  hour, 5.1 past 21 minutes) on every open (#647); **files with more than 256 channels** get
  a waveform overview again instead of reading every sample on every repaint (#651).
- **A damaged MP4 edit list** can no longer overflow the video time arithmetic (#685).
- **Dragging an effect to another slot** with its Rack Effect window open: the window now
  goes with the effect instead of editing what moved into the old slot (#707).
- **A file name that isn't valid Unicode** on the command line (double-clicking such a file on
  Linux) no longer crashes AudioCraft at start (#716).
- `looks_runnable`, which keeps Windows from stopping on its 16-bit program box, has its test
  back (#710).

### Issues list
- 10 issues fixed and verified, in `FIXED.md` (#646, #647, #650, #651, #652, #685, #707, #710,
  #716, and #727 found and fixed here). `ISSUES(253).md`: no High issue left.

## 0.36.1 (2026-12-13)

### Fixed: faster with tool windows open
- **Windows on craft-ui** (Preferences, Help, the converter, the Console and the others) laid
  out their contents up to three times a frame; now once.
- **Help** draws only the commands in view in its list, not all of them: with Help open, a
  frame took about 9 ms more than without it, now well under 1 ms.
- **Convert Unsupported Files** no longer looks for FFmpeg on disk twice every frame (once a
  second, and at once after a download, a removal or a choice).
- The test suite's slowest tests are about 30 % faster (ISSUES #645, fixed in part).

## 0.36.0 (2026-12-13)

### Changed: three more windows on craft-ui
- **The Console, Amplitude Statistics and Frequency Analysis** open in craft-ui's own window,
  like Preferences and Help: moved by the title, resized by the edges, where you left them next
  time. The Frequency Analysis graph and the Console's lines fill the window as before.
- `--shot-dialog console`, `stats` and `freq` take screenshots of them.

### Fixed
- **Cancel in Convert Unsupported Files** waited for FFmpeg's next progress line, so an FFmpeg
  that stalled could not be stopped until it went on. Cancel now acts within a moment (ISSUES
  #644). The converter's test is 4 seconds faster with it.

### Issues list
- #644 found, fixed and verified (in `FIXED.md`); #645 opened: the full test run takes 104 to
  123 s, near the 120 s limit. `ISSUES(183).md`.

## 0.35.1 (2026-12-13)

### Fixed
- **Convert Unsupported Files** opened taller than what it shows, with empty space under its
  buttons. Convert (or Cancel Converting), Open Converted and Close now stand in the window's
  footer, as in Preferences, and the window starts shorter.

## 0.35.0 (2026-12-13)

### Changed: more of AudioCraft on CraftLibs (tasks 3, 4 and 6)
- **Waveform peaks** come from CraftLibs (`craft-audio` peaks). The media cache now holds
  CraftLibs peak files, which are used only while the file they came from is unchanged and whole;
  the old cache files are deleted and rebuilt once. The waveform looks as before. A long take's
  peaks are rebuilt after an edit on several threads (about 80 ms for 20 minutes of stereo).
  `--bench` has a row for it.
- **AIFF files are written by CraftLibs.** The samples, dither included, are the same as before;
  an odd-length 8-bit mono file now gets the pad byte AIFF needs.
- **The 19 old SoundCraft effects** that already opened as CraftLibs effects (EQ 1-Band and
  7-Band, Compressor, Expander/Gate, De-Esser, Maximizer, Room and Plate Reverb, Mod Delay,
  Chorus, Flanger, Phaser, Pitch Shifter, Gain, Trim, Invert, Dither, Saturator, Signal
  Generator) are removed from the program. Nothing sounds different: a session naming one
  already opened on its CraftLibs replacement.
- Task 5 (CraftLibs' effects library itself instead of AudioCraft's copy) waits for CraftLibs to
  make its FFT public.

### Fixed
- The Linux test build failed to compile: a Unix-only test still called the decoders list
  removed in 0.33.0. It now checks the converter's trust filter, in a private folder (REVIEW 194).

### Issues list
- 9 issues about code that left with the bundled FFmpeg are closed and listed in `FIXED.md`
  (#347, #348, #361, #362, #406, #436, #442, #503, #643); #383 now points at the converter's
  download; #475 is fixed by the resizable CraftLibs window (0.34.0). `ISSUES(182).md`.

### Tests removed with their code
- `soundcraft_and_craft_effects_compared` (compared the removed effects with their CraftLibs
  replacements; its last table is in `docs/COMPARISON.md`), and the 19 removed effects' entries
  in `tests/golden/builtin-effects.json`.

## 0.34.0 (2026-12-13)

### Changed: windows on craft-ui (CraftLibs task 2)
- **Preferences, Help, Relink Media, the Rack effect windows, the Track EQ and Convert
  Unsupported Files** open in craft-ui's own window: moved by the title, resized by the edges,
  where you left them next time. Preferences' buttons stand in the window's footer.
- **Export Video with Mix** shows its progress in craft-ui's progress window.
- **The snap targets** (the arrow beside the magnet in the Multitrack editor) open a craft
  popover; the tool buttons beside it still answer while it is open.
- Escape in Preferences behaves as before: it clears the search first, a field keeps it, and
  then it closes the window (ISSUES #333, #334).

## 0.33.0 (2026-12-13)

### Changed: no more FFmpeg inside AudioCraft (CraftLibs task 1)
- **Videos are read by AudioCraft itself**, through CraftLibs: MP4, MOV, 3GP, MKV, WebM, AVI,
  MPEG-TS/PS and Ogg files; H.264, HEVC, VP8, VP9, AV1, MPEG-1/2, ProRes, DNxHD/HR, Motion JPEG,
  FFV1 and Theora pictures; AAC, MP3, MP2, AC-3/E-AC-3, Opus, Vorbis, FLAC, ALAC and PCM sound.
  Import, the frame under a stopped playhead, playback and the colour conversion work as before.
- **Export Video with Mix** copies the picture of an MP4 or MOV video as it is (no quality lost,
  no re-encoding) and puts the mix under it as AAC; a cut starts on its exact frame. It writes
  MP4 and MOV (not MKV, WebM, AVI, WMV or MPG any more).
- **MP3 and AAC export** use CraftLibs' encoders, with the tags, and an MP3 still plays exactly
  its length.
- The bundled FFmpeg is gone: a smaller download, nothing else shipped, and nothing run to read
  or write a file. Preferences > Video no longer has a decoder section.

### Added
- **Convert Unsupported Files** (File menu, Preferences > Video): the few formats CraftLibs can't
  read (WMV, WMA, ASF, FLV, AMR, RealMedia, Monkey's Audio, WavPack, Musepack; DivX/Xvid, WMV or
  H.263 pictures; DTS or AMR sound) are converted once into formats AudioCraft reads: sound to
  FLAC or WAV, video to MP4 (H.264 + AAC) or its sound alone. Files or whole folders, progress
  per file, Cancel, a summary and Open Converted. The originals are never changed. It uses an
  FFmpeg you get on request: a pinned official build downloaded over HTTPS and checked against
  its SHA-256 before it runs (Windows and Linux; size, source and licence shown first; removable),
  or one you already have. Opening such a file offers the conversion.

### Removed
- The tests of the removed FFmpeg search, build copy and decoder picker (items 26, 63, 180, 192, 195, 196, 197,
  199, 300, 317, 336, 347, 376, 377, 503 and the bundled-copy tests); the export and import tests
  now run on every system on the video fixtures in `tests/fixtures/video`.

## 0.32.13 (2026-12-13)

### Fixed (ISSUES.md)
- **Effects:** the Multiband Compressor processes every channel of files with more than eight
  (423); in the FFT Filter and fade-curve editors a point dragged past its neighbour stops there
  instead of moving the neighbour (529).
- **Fades:** with "Smooth curves through fade points" off, a fade's segments are straight, on
  screen and in playback (530).
- **Effects Rack:** after dragging an effect to another slot or removing one, the picked effects
  are still the ones you picked (532); automation lanes no longer move onto an effect that was
  already in the rack, and two builds of one plug-in (VST3 and CLAP) no longer share lanes (610).
- **Decoder download:** a download is limited to 1 GB and an hour (384), and reading a decoder's
  version reads at most 64 KB (510).
- **Icons:** the icon reader understands exponents and compact arc flags (568).
- **Developer tools:** `--bench results-0.29.2` keeps the full name (566); `check-case.py` finds
  case mismatches on Windows and runs in the Linux CI (577); the fix-list report no longer calls
  a clippy run stopped in vendor/ a clean run (584).
- **Tests and docs:** a test restores the working folder even when it fails (442); a test now
  really checks that negative-length clips are dropped (473); a comment updated (598). #472 was
  not a bug (a test now shows it) and moved to FIXED.md.

## 0.32.12 (2026-12-13)

### Fixed (ISSUES.md)
- **Effects:** the Flanger, Chorus, Analog Delay and Phaser no longer slow the computer down
  as their echoes fade out (418); the Phaser works on low-sample-rate files instead of
  silencing everything after it (420); an absurd EQ gain from a damaged session no longer
  silences the band for good (421); Vocal Tract keeps its voice with very strong vibrato (424).
- **Automation:** dragging a keyframe on a plug-in setting whose range is broken no longer
  crashes; nor does drawing its knob (544).
- **Multitrack:** a clip name that starts with spaces is never shortened to a bare "…" (478).
- **Decoder download:** a checksum list with a hash and no file name no longer vouches for
  every file in it (385).
- **Tests and docs:** two tests that silently skipped their checks now always run them
  (441, 463); `--help` lists every option (587); misplaced and outdated comments fixed (348,
  357, 366, 443).

## 0.32.11 (2026-12-13)

### Changed
- **craft-libs** updated to main at `d3625865` (13 Dec 2026, from `1f5cb949` of 25 Nov), with the
  egui and winit forks it pins (`dab3e05b`, `60d49bec`). `vendor/craft-libs` holds the whole new
  workspace and `vendor/crates` was vendored again (625 crates), so `cargo build --offline
  --locked` still works. One call needed changing (the Waveform/Multitrack switch). The look is
  unchanged (the main views compared pixel by pixel; only icon anti-aliasing differs) and so is
  the sound (every audio test passes). Details in `docs/CRAFT-LIBS.md`.

## 0.32.10 (2026-12-13)

### Fixed (ISSUES.md)
- **Command line:** `--bench` prints its results in a Windows console (434) and never takes the
  next option as its file name (435); `--batch ... --out` refuses a name that isn't .wav, since
  the batch run writes WAV (576).
- **Multitrack:** Edit Original in a clip's right-click menu opens the clip's file again (553);
  the Mixer's R button can't arm a track with no input (560); the snapping choices in the Tools
  dropdown are kept for the next start (555); grouped clips no longer rebuild the group numbers
  for every clip on every frame (558).
- **Markers:** Import Markers in the Waveform editor is one undo step (546).
- **Effects:** a new preset never gets an existing preset's name (533); Bypass in the Plug-ins
  panel can be undone (534); Vocal Tract says "night" and "high" with an "ai" sound (535);
  switching the Graphic Phase Shifter to 180° updates the preview and Apply (536).
- **Build and CI:** the Windows build unpacks FFmpeg without `unzip` (643); the decoder tests
  pass on Linux (642); a Linux build made on Windows gets the right FFmpeg name (436); the
  packaging check reads the Python build scripts and whole paths (444, 582);
  `compare-bench.py --names` with one name prints the usage (588); the fix-list report links
  the commit it was made from (445), and a deleted branch no longer shows a failed run (579).

## 0.32.9 (2026-12-12)

### Fixed (ISSUES.md)
- **Keys:** Space and Enter releases are kept for buttons when no shortcut took their press
  (454); keys over the Effects Rack use where it is now, not where it was two frames before (548).
- **Media Browser** lists every kind of session file (.sesx, .acsession, .audiocraft, any letter
  case) and opens one in the Multitrack editor (427).
- **Preferences > Video** no longer shows "Other:" after a cancelled choice (347).
- **Menus:** the Effects Rack's panel menu has Copy, Cut, Paste and Remove Effects, and the
  Diagnostics panel menu has Scan and Repair All (356).

## 0.32.8 (2026-12-12)

### Fixed (ISSUES.md)
- **Panels:** closing or undocking a panel from its menu, and docking a panel window back, are
  kept for the next start (460).
- **Windows title bar** follows Brightness and Saturation changes too (458).
- **Effects Rack:** moving, duplicating or adding a track no longer leaves the rack's picked
  effects pointing at another track (547); Ctrl+V with no rack shown says why (549).
- **Spectrogram** no longer shows another file's picture after a file is closed (557, in part).
- **Save Changes:** Save All closes the files it saved, as Save does (455).

## 0.32.7 (2026-12-12)

### Fixed (ISSUES.md)
- **Selection/View:** a time display picked from its panel menu sticks (456).
- **Zoom Out (Amplitude)** stops at the same level wherever it is clicked (457).
- **Keyframes** dragged past one another keep their own curves (432).
- **Rename Track / Rename Marker** rename the track or marker they were opened on, even after
  an edit meanwhile (428).
- **Preferences:** the copy of a damaged preferences file keeps its exact contents (562); the
  Audio Hardware page's duplicate auto-scroll box, which ignored Cancel, is gone (use View >
  Auto-scroll During Playback) (459).

## 0.32.6 (2026-12-12)

### Fixed (ISSUES.md)
- **Video import:** a video whose sound runs far past its claimed length no longer fills the
  memory (406); a video claiming a huge width no longer makes gigabyte-sized preview frames
  (524).
- **Shortcut sets:** importing a set with keys this version can't read leaves those commands
  their own shortcuts (349).
- **Diagnostics:** Mark Audio can be undone (355).
- **Copied clips:** a copied clip whose file was closed is no longer pasted as silence, and its
  file is kept by Close Unused Media (602), which now names the files it keeps for Undo (604).

## 0.32.5 (2026-12-12)

### Fixed (ISSUES.md)
- **Workspaces:** a damaged panel size in the workspaces file is repaired when it loads, so
  the splitter works again (619).
- **Match Loudness** always measures the newest version of a file (620).
- **Pitch display:** its background analysis stops when the display is closed or another
  editor is shown (621).
- **Damaged sessions:** automation lanes of effects past the 64 a rack keeps are dropped with
  them (606).
- **AI assistants:** the list of changes never drops changes without saying so (395).

## 0.32.4 (2026-12-12)

### Fixed (ISSUES.md) — AI assistants (MCP)
- At "Navigate & play", an assistant can no longer turn the metronome or the volume lane on
  and off without asking (they change the session) (392, 495).
- The Allow window no longer promises Ctrl+Z for commands that have no undo: recording,
  workspaces, preferences, and markers and the file's rack in the Waveform editor (393, 496).
- A request that waited too long gets an error answer instead of none (499); requests queued
  when the MCP settings change are told so (502).
- An automation lane on a setting with no usable range says that, not that its effect is gone
  (597).

## 0.32.3 (2026-12-12)

### Fixed (ISSUES.md) — AI assistants (MCP)
- The server refuses requests from a sandboxed page (`Origin: null`) and from a local page on
  another port (397, 500); a server that can't start (its port taken) is tried again every
  250 ms instead of on every frame (398).
- Setting the same automation again no longer marks the session as changed (501).
- An assistant can't add a 257th track; moving a grouped clip moves its whole group, and one
  clip of a group is not removed on its own (396).
- The list of changes includes an edit made when a file's undo history is full (391, in part).

## 0.32.2 (2026-12-12)

### Fixed (ISSUES.md)
- **Opening a session** that is no regular file (a folder, or a device or pipe on Linux and
  macOS) is refused at once instead of reading without end (411).
- **Video export** never writes over the video it reads (409).
- **Relink Media:** two missing files found at the same place no longer become two open copies
  of one file (516).
- **Saving as .sesx:** volume envelopes louder than about +6 dB, which that format lowers, are
  named in the compatibility window first (408); reading an AudioCraft .sesx inside another
  read keeps the outer file's rules (605).

## 0.32.1 (2026-12-12)

### Fixed (ISSUES.md)
- **Opening files:** a file whose metadata can't be read no longer stays "loading" for ever
  (410); waveform peaks follow the "clip float files on open" setting (373).
- **MP3/AAC export:** a failed export no longer leaves a large temporary WAV behind, and very
  long audio (over about 6.5 hours) exports instead of failing with advice about WAV files (374).
- **Insert Files and Open Append** show audio files first, and Insert Files no longer opens a
  session picked there in place of the open one (523).
- **Revert to Saved** brings back the file's sample type and markers as saved, so the next Save
  writes what is on disk (412, in part).

## 0.32.0 (2026-12-12)

### Added
- **Right-click a panel's tab** for that panel's menu. The menu names the panel at its top and
  in its items (Close Markers, Float Markers, Close All Tabs Except Markers...), so it is clear
  that Close closes only that panel; the ≡ button's menu reads the same way.

### Fixed (ISSUES.md)
- **AIFF and FLAC files** open at the depth they were stored at (16 or 24 bits), instead of as
  32-bit float, so Save keeps their depth (590).

## 0.31.9 (2026-12-12)

### Fixed
- **Workspaces:** the Video panel no longer stays in the Default workspace (or any workspace
  without one of its own) after a video was imported once: it is shown for the video and gone
  at the next start, unless you opened or moved it yourself. A Video panel left behind that
  way before is taken out once.

### Fixed (ISSUES.md)
- **Export dialog:** a folder on a share that doesn't answer no longer freezes the window (634);
  a name that is shortened or holds characters a file name can't is said, and a name of only
  dots is saved as "Untitled" (603).
- **Selection/View:** changing a View field no longer moves the playhead (637).

## 0.31.8 (2026-12-12)

### Fixed (ISSUES.md)
- **Splitting a clip** inside a long fade leaves each part a fade that fits it (405).
- **Damaged sessions:** a clip group id near the largest number no longer gives every new
  track and clip the same id (403).
- **Speed change:** an extreme or invalid speed is limited, never an attempt to make billions
  of samples (422).
- **Essential Sound:** Apply with Reduce Noise no longer hangs on a file with a sample rate of
  6 Hz or less (627).
- **Undo:** typing a marker's name (or another name) is one undo step once you leave the field,
  not one per letter (638).

## 0.31.7 (2026-12-12)

### Fixed (ISSUES.md)
- **Never crash when the system runs out of threads:** video playback, frame previews, video
  import, the decoder check, the spectrogram, waveform peaks, batch processing, speech, the
  decoder download and Clear Missing now give an error or try again instead of closing
  AudioCraft (413, 525, 563, 594).
- **Exports:** an effect that fails inside a multi-core export now makes the export report a
  failure, instead of a silent gap and clips rendered without their effects (488).
- **Audio inputs:** if the check of how many inputs a device has gives no answer, it is asked
  again, so an 8-input interface no longer stays at 2 inputs (375).

## 0.31.6 (2026-12-12)

### Fixed (ISSUES.md)
- **Releases:** a newer push no longer cuts off a release halfway (a release missing
  downloads is completed from the same build), and the Build workflow started by hand on a
  branch no longer publishes a release (433, 578).
- **Installer:** a file opened through the installer by a relative path is found (437); a
  second copy installed with `--dir` and its uninstall leave the first copy's Settings entry and
  shortcuts alone (438, 580); uninstall still removes the files when audiocraft.exe is already
  gone (439); a shortcut that can't be made no longer stops the install before it is listed
  in Settings (581); a folder with `%` in its name is removed after uninstall (586).
- **Time ruler:** minute marks no longer read "2:60" (552).
- **Icon:** a size of 0 no longer panics (567).

## 0.31.5 (2026-12-11)

### Fixed (ISSUES.md) — the Windows installer
- **Uninstall** no longer leaves uninstall.exe and the folder behind when its closing message
  stays open a while (569); with AudioCraft still running it asks to close it first and removes
  nothing until then, and names any file it could not delete (575).
- **Paths with a typographic apostrophe** (O’Brien) no longer make the install fail (571).
- **OneDrive Desktop:** the desktop and Start menu shortcuts go where Windows keeps them, so
  they are seen, kept by updates and removed by uninstall (572).
- **Choosing another folder** installs into an AudioCraft folder inside it, so files already
  there are never replaced or later deleted (573).
- **Updates on a profile with letters such as é** read the installed copy's folder correctly
  (574).

## 0.31.4 (2026-12-11)

### Fixed (ISSUES.md)
- **Appearance:** with Brightness or Saturation moved, the colours are worked out once per
  setting instead of on every lookup, so the interface no longer stutters (450).
- **Faster builds:** a build with nothing changed no longer runs the build script again
  (570).
- **Tests:** the tests for items 92, 93, 372, 390 and 493 now reach the checks they are
  about, so they fail when the fix is undone (462, part of 622).

## 0.31.3 (2026-12-11)

### Fixed (ISSUES.md)
- **Recording under heavy load:** with a busy mix, short input blocks no longer give up while
  the playback holds the engine for its own block, so real input is no longer replaced by
  silence in the take (340).
- **Effects cleared while recording or seeking:** playback keeps time with the take while
  effects are cleared, and the new start is set together with the cleared effects, so no
  sound from the old place leaks into them (341).
- **Clip effects with latency:** such a clip now plays in time with the other clips, and its
  last samples are no longer cut (485).
- **Plug-ins on files with more than two channels:** the channels the plug-in does not process
  are delayed by its latency, so every channel stays in step (490).

## 0.31.2 (2026-12-11)

### Fixed (ISSUES.md)
- **Files that can only be read in part:** when reading a file stops partway (a network share
  that drops, a damaged file) AudioCraft now says so and opens what was read; Save no longer
  writes that part over the whole original (use Save As) (371).
- **Relink Media:** an edit made while a relink is still reading the new audio is kept; the
  relink is not applied and its row says why (404).
- **Damaged or hostile sessions:** the keyframes of a whole session are limited too (200,000
  in all), so many clips full of keyframes can no longer run AudioCraft out of memory (600).
- **VST3 plug-ins:** a plug-in remembered from an earlier scan is loaded only from a folder in
  use now (`AUDIOCRAFT_PLUGIN_PATH`, or the standard folders and your added ones) (360).

## 0.31.1 (2026-12-11)

### Fixed (ISSUES.md)
- **Fade handles:** after Undo, a later fade (for example Favorites > Fade Out) is no longer
  taken for the handle fades; dragging a handle keeps that step instead of cutting it from the
  history and bringing back the undone fade (625).
- **Stretch and Pitch preview:** a new selection, an edit, Undo or another file renders the
  preview again, instead of playing the old selection's or file's stretched sound (628).
- **Recording in the Waveform editor:** the take goes into the file it was recorded into, even
  when another file was opened meanwhile; if that file was closed, the take becomes a file of
  its own (630).
- **Files still loading:** an edit on a file whose audio is still being read is refused, and
  the status bar says so, instead of being made and then lost when the audio arrived (633).

## 0.31.0 (2026-12-11)

### Added
- **Window > Console** (also a command, `window.console`): everything AudioCraft reports in
  one window: the status bar's messages, message boxes, AI assistant activity, and every
  warning and error the program and its plug-ins write (crash reports included). A filter,
  "Warnings and errors only", Clear, Copy and Save As. The newest 10,000 lines are kept.
- **Save to a log file** (a switch in the Console, kept in the preferences, off by default):
  every line is also written to a file of the day, `Logs/audiocraft-<date>.log` in the
  settings folder (Open Log Folder shows it); a crash's report is kept there too.

## 0.30.11 (2026-12-11)

### Fixed (ISSUES.md)
- **Save format and Undo:** a format chosen in the Properties panel (or set when a file goes
  into a session) is kept by Undo and Redo, instead of Save quietly writing the old one (611);
  after Relink Media, Undo no longer brings back the old file's bit depth (615).
- **Track EQ:** closing it no longer renames another edit's undo step (for example a clip move
  made after the EQ change) or cuts off Redo (612).
- **Keyboard Shortcuts:** if that dialog is closed from outside while a key is being recorded
  (another question takes its place), the shortcuts work again afterwards (626).

## 0.30.10 (2026-12-11)

### Fixed
- **Number fields:** pressing Enter in a number or time field you type in (Preferences, an
  effect's number boxes and sliders, the Properties panel, Match Loudness, the Selection/View
  times, dialogs) takes the number and ends the editing; the field kept its caret, so nothing
  seemed to happen until a click elsewhere.

## 0.30.9 (2026-12-11)

### Fixed (ISSUES.md)
- **Delays while playing:** a new Delay, Analog Delay or Chorus/Flanger no longer makes its
  lines on the audio thread (595), and an Analog Delay whose time and spread together are very
  long no longer grows them there (607). Guitar Suite's Mix going below 100 % while playing no
  longer allocates there either (608).
- **Shift+Delete on Windows** (sent by Windows as a Cut) is always Ripple Delete, never Cut
  (613).
- **An empty selection** (Select to Start at the start, Select to End at the end) makes Crop,
  Cut, Copy and the effects do nothing, instead of emptying the file or the clipboard (614).
- **Preferences:** Esc in a text field such as the port no longer closes the window and undoes
  every change; only Esc in the search clears the search (616).

## 0.30.8 (2026-12-11)

### Fixed (ISSUES.md)
- **Opening several files at once from Explorer** opens them in one AudioCraft window: starts
  at the same moment no longer each open a window of their own (504).
- **Handing files to the running AudioCraft:** a new start sends the file paths and the
  hand-over key only after the program listening has proved it is that AudioCraft (another
  program on a left-over port learns nothing; 505).
- **AI assistant requests:** in a batch, the steps that move the selection or the playhead are
  shown in the Allow window with the change they lead to, in the order they run (492).

## 0.30.7 (2026-12-11)

### Fixed (ISSUES.md)
- **AI assistant requests (Allow / Deny):** the window names the very clip, effect and
  keyframe a change acts on, and a command shows the selection and playhead it will use; if
  any of them changed before you answer, Allow refuses it instead of acting on something else
  (386, 387). Every argument of a change is shown in full (388). A change whose assistant
  already gave up waiting is never run on Allow, so it can't run twice (389). The Allow buttons
  wake a moment after the window appears, so a click meant for the timeline can't allow a
  change (497). While a dialog waits for you, assistants can only look (498).

## 0.30.6 (2026-12-11)

### Fixed
- **"Unsupported 16-Bit Application" window:** AudioCraft never starts a file named `.exe`
  that is not a Windows program (a stub, a broken or cut-off download, a text file named
  `ffmpeg.exe`) when it looks for or checks a video decoder; Windows showed that window and
  waited for a click. A test for 0.30.4 started such a file and held the whole test run.

## 0.30.5 (2026-12-11)

### Fixed (ISSUES.md)
- **Decoder downloads (Preferences > Video):** a downloaded build replaces the one already
  there only once it is checked to run on this computer (359); the old build is moved aside
  and comes back whole if the new one can't be put in place, and no staging folder stays
  behind (358).
- **Decoder downloads on Linux and macOS:** a build unpacked under a group-writable umask
  (002, common on Linux) and AudioCraft's data folder are made the person's own, so the build
  is found right after the download (351, 507).

## 0.30.4 (2026-12-11)

### Fixed (ISSUES.md)
- **Video import:** the system's FFmpeg on PATH is used only when it runs (and, on Linux and
  macOS, passes the ownership checks), as for export; a stub or broken one is not (377).
- **Import Application Settings:** a settings file no longer chooses the program AudioCraft
  runs as the video decoder, nor turns the AI assistants' server on or changes how it asks:
  this computer's own values stay (400).
- **Sessions on Windows:** a media path written in a device form that reaches a server
  (`\\.\UNC\...`, `\\?\GLOBALROOT\Device\Mup\...`) counts as a network path, so opening a
  session someone sent never connects to that server (512).

## 0.30.3 (2026-12-11)

### Fixed (ISSUES.md)
- **Decoders:** a decoder folder given as a relative path in Preferences > Video is no longer
  searched (a program planted in the working folder could run on an export); on Linux and
  macOS what a chosen folder holds passes the same ownership checks as any other (376).
- **Decoders:** checking a decoder's version gives up after its 5 s limit even when the
  program leaves a helper holding its output (Preferences > Video no longer hangs; 378).
- **Decoders:** a download being unpacked (the hidden `.staging` folder) is never listed as an
  installed decoder or run (503).
- **Import Application Settings:** a settings file can no longer set this computer's AI
  assistant access token (513), nor write the hand-over file under another letter case such as
  `Instance.json` (514).

## 0.30.2 (2026-12-11)

### Fixed (ISSUES.md)
- **Play:** a moment when the audio thread could not get to the engine while nothing was
  playing no longer skips the start of the next Play (or cuts the start of a take); only blocks
  missed during the same playback are made up for (350).
- **Record:** input blocks missed before Record (monitoring, nothing recording) no longer start
  the new take with silence; missed input goes only into the take that was recording (367).

## 0.30.1 (2026-12-11)

### Fixed (automated review fix list)
- **Dependencies:** serde_json 1.0.154 -> 1.0.157 (RUSTSEC-2026-0649, -0650, -0659: a JSON
  value from an untrusted file could overflow the stack, skip validation or give a bad error
  message); serde, serde_core and serde_derive 1.0.229 (yanked) -> 1.0.230. Vendored from
  crates.io with their checksums checked.
- Not changed: chrono, ttf-parser, zbus_names, zvariant and zvariant_derive are reported as
  unmaintained (no fixed version exists); they come in through other libraries.

## 0.30.0 (2026-12-10)

### Added
- **Several sessions open at once:** opening or making a multitrack session keeps the one you
  were editing open, unchanged (unsaved changes, undo history, pre-renders and its video
  included), instead of closing it and its media. The Files panel lists every open session;
  double-click one to edit it again, or use File > Switch to Next Open Session. Opening
  several sessions together opens them all.
- Closing: a file another open session uses stays open (File > Close, Close Unused Media,
  Close Session and Its Media). Closing the session you edit brings forward the one opened
  last. Close All and quitting ask about every open session with unsaved changes and save
  each to its own file.

### Changed
- Opening a session no longer asks to save the open one first (it stays open).
- A video now goes with the session it was opened in: a newly opened session starts without
  the previous session's video, and the video comes back with its session.

## 0.29.14 (2026-12-10)

### Fixed
- **Pre-render:** a bus track with clips of its own (other tracks play into it) now
  pre-renders those clips too when Pre-render is on; its input from the other tracks and its
  effects stay live. Before, such a bus was skipped, so the pre-render bar stayed empty over
  its clips (a session starting with them showed only the later tracks as ready).

## 0.29.13 (2026-12-10)

### Fixed (ISSUES.md)
- **Metronome:** with an effect that delays the sound on the Master (a look-ahead limiter),
  the click comes on the beat instead of late by that delay (484).
- **Adding effects while playing:** every built-in effect now makes its buffers when it is
  built, and a file's effects are made ready for the file's own channel count, so no effect
  sizes anything on the audio thread when it starts playing (641).

## 0.29.12 (2026-12-10)

### Fixed (ISSUES.md)
- **Adding effects while playing:** the Convolution, Studio, Full and Surround Reverbs, the
  delays, chorus and flanger, the noise reductions, DeReverb, Automatic Pitch Correction, the
  Graphic Phase Shifter and the EQs make their buffers when they are built, so adding one
  while playing no longer drops out (417; the remaining effects are 641).
- **Automation behind a latent rack:** with a pre-fader rack that delays the sound, volume,
  pan and Mute automation are heard where they were drawn instead of early by the rack's
  latency (482).
- **Tests:** #487's test passes run on its own (640).

## 0.29.11 (2026-12-10)

### Fixed (ISSUES.md)
- **Automation:** moving a fader or making any other edit while playing no longer puts
  automated effect settings back to their static values for a moment (486).
- **Opening sessions:** an envelope with more than 20,000 keyframes is thinned along its
  whole length instead of losing everything after keyframe 20,000; the status bar says when
  this happened (599, in part).
- **Plug-in windows:** an open plug-in window no longer stays on an old instance after the
  playing one is replaced while playing (342).

## 0.29.10 (2026-12-09)

### Fixed
- **Sliders, number fields and knobs:** a drag no longer stops after the first value change
  when the setting keeps whole numbers or rounds what it gets (Preferences > Control Surface's
  requests-a-minute slider, Most cores, the Properties panel's Pan and Height, the Effects
  Rack's Mix, the brush bar, Match Loudness, dialog number fields, effect counts); knobs and
  blue drag numbers add up slow drags instead of standing still.

### Fixed (ISSUES.md)
- **Extra output devices:** a block missed under load fades out instead of clicking, and the
  device stays in step with the main output instead of falling behind (591).
- **EQ automation:** after a band is added while playing, automating the EQ no longer copies
  it on the audio thread (592).
- **File > Close:** a file an undo step still uses stays open, so Undo never brings back a
  clip without its file (601).

## 0.29.9 (2026-12-09)

### Fixed
- **Automation lanes:** a short track with its automation lane open no longer shows its
  automation row (Read and the lane button) on top of the track's name and volume; the lane's
  own header then holds the button that hides the lane.

### Fixed (ISSUES.md)
- **Extra output devices:** a second output waits a limited time for the engine and plays
  silence for a block it can't have, instead of waiting without limit (368).
- **Pre-roll:** a track sent to a hardware output pair no longer allocates memory on the audio
  thread for every pre-roll block (487).
- **Plug-in automation:** an automated plug-in setting is sent alone, not every setting of the
  plug-in on every block (481).
- **Effects with lists (EQs):** live automation no longer copies the effect on the audio thread
  while a rebuild is under way (352).

## 0.29.8 (2026-12-09)

### Fixed (ISSUES.md)
- **Spectral pitch display:** a new edit stops the previous whole-file pitch analysis instead of
  leaving it running (556).
- **Audio engine:** fading effect tails no longer slow the audio thread down (flush-to-zero is
  on in the output callback, 489).
- **Delays:** automating a delay time (Delay, Analog Delay, Chorus/Flanger) no longer allocates
  memory on the audio thread (416).
- **Reverbs:** automating Decay or Pre-delay on the Studio, Full or Surround Reverb keeps the
  tail instead of restarting the reverb at every step (528, in part).

## 0.29.7 (2026-12-09)

### Fixed (ISSUES.md)
- **Convert for Audition:** bent fades keep their shape (517).
- **Slip tool:** a stretched clip slips by the right amount and stays inside its file (554).
- **Workspaces:** saving while a panel is maximised saves the whole layout (452).
- **Match Loudness:** the panel no longer reads every sample of every file on every frame (448).
- **Preferences:** Esc in the search clears it instead of cancelling the whole window (451).
- **Assistants (MCP):** get_changes says when another session was opened instead of reporting
  an Undo (394).

## 0.29.6 (2026-12-09)

### Fixed (ISSUES.md)
- **Waveform right-click menu:** Select Inverse works (550), and Copy To New and Save Selection
  As open the new file at its own start, without the old file's view and selection (551).
- **Relink Media:** relinking to a file that is already open keeps every undo step playing it
  (353).
- **Session files:** racks, Track EQ bands and keyframes are kept within limits when a session
  opens, so a damaged or hostile file can't hide effects or run AudioCraft out of memory
  (518, 522).
- **Generate Tone:** long tones stay clean instead of getting noisier over the minutes (415).

## 0.29.5 (2026-12-09)

### Fixed (ISSUES.md)
- **Keys after 0.29.2:** Shift+Delete is Ripple Delete again on Windows (538); Ctrl+V reaches
  AudioCraft even after a picture was copied elsewhere, because AudioCraft's Copy now puts a
  short note on the system clipboard (539); the Effects Rack slot menu's Copy, Cut and Paste
  Effects act on the effects again (540); a floating Effects Rack takes Ctrl+C/X/V and Delete
  (541); Copy, Cut, Paste and Delete from menus, the palette or an assistant act on the editor,
  only key presses follow the mouse (545).
- **Workspaces:** a damaged panel size no longer crashes a splitter drag (449).
- **Waveform:** a Shift+click on the cursor no longer selects the whole file (542).
- **Split Clips at Markers:** every marker splits its clip (543).
- **Track EQ:** opening and closing it without a change no longer touches the undo list (559).

## 0.29.4 (2026-12-09)

### Fixed (ISSUES.md)
- **Assistants (MCP):** a clip or track number that isn't a whole number is refused; it edited
  the track instead of the clip (493).
- **Ripple Delete:** deleting overlapping clips moves the later clips by the right amount (519).
- **Close Unused Media:** files an Undo would bring back are kept open (521).
- **Track automation:** an effect put in another effect's slot no longer takes over its
  automation (419).
- **Export:** the suggested name always stays in the chosen folder (407).
- **Deleting tracks by their headers:** a deleted bus no longer leaves sends and outputs pointing
  at nothing (425).
- **Preferences:** changing an audio or MIDI device no longer saves the other changes you then
  Cancel (447).
- **Waveform markers:** checked that moving, renaming or deleting a marker is its own undo step
  (429).

## 0.29.3 (2026-12-09)

### Fixed (ISSUES.md)
- **Start-up:** a damaged workspaces file no longer crashes AudioCraft (399).
- **New Audio File:** OK no longer closes the other open files and loses their unsaved edits
  (537).
- **Long files:** building a long file's waveform no longer starts hundreds of threads (369).
- **Assistants (MCP):** automating a plug-in setting with no usable range is refused instead of
  crashing (390).
- **Waveform loops:** a loop whose end is at or before its start plays on instead of holding one
  sample (372).
- **Effects Rack:** Apply on a rack of switched-off effects keeps them (526).
- **Shortcuts:** Reset All Shortcuts leaves your named set as it was (343).
- **Guitar Suite:** its Mix knob works (414).
- **Parametric Equalizer:** where two handles share a spot (L and HP, H and LP), clicking again
  takes the other one (474); opening the EQ no longer cuts band gains past 15 dB or
  frequencies above 22 kHz (527).
- **Saving:** 32-bit files saved as AIFF or FLAC keep 24 bits instead of 16 (370).
- **.sesx:** AudioCraft's own .sesx files keep small pans (1 %) and volumes above +12 dB (401, 402).
- **Undo:** Undo after Convert Sample Type brings the old bit depth back (426).
- **Clip groups:** splitting a grouped clip keeps both halves in the group (520).

## 0.29.2 (2026-12-09)

### Fixed
- **Ctrl+C, Ctrl+X and Ctrl+V:** they work from the keyboard again. The window sent them as
  clipboard events that the interface toolkit kept for its own commands, so Copy, Cut and Paste
  never ran from the keys (only from the Edit menu); text fields keep their own copy and paste.
- **Copy and paste follow the mouse:** with the pointer over the Effects Rack, Ctrl+C, Ctrl+X,
  Ctrl+V and Delete act on its picked effects; over the editor they act on the audio or clips,
  even if the rack was clicked last. Over the rack with nothing picked (or nothing copied), the
  status bar says what to do.

## 0.29.1 (2026-12-08)

### Fixed
- **Parametric Equalizer:** the high-pass and low-pass handles, switched on, no longer hide
  behind the L and H handles: they are drawn on top as rings with their names under them, a
  click on that spot takes them, and band names that would meet stack instead.
- **Rack Effect window:** it fits its contents and can no longer be resized (resizing left the
  effect's controls at their size inside a bigger or clipped frame).
- **Clip headers:** a clip's name, gain and stretched length never run into each other: the gain
  and length show while there is room, and the name is shortened with "…" to what is left.
- **Effect windows:** no overlapping text: the frequency and scale numbers under graphs and
  sliders leave out the ones that would touch, long knob names get wider knobs and stay clear of
  the value above them, guide names (thresholds, crossovers, Limit) stack, and Amplify's precise
  slider sits under the knob instead of running past the window's edge. The Phaser's and
  Chorus/Flanger's knobs no longer register twice (egui's "widget ID" warnings).
- A test opens every effect's window and fails if any two of its texts overlap.

## 0.29.0 (2026-12-08)

### Added (ISSUES.md)
- **MIDI devices:** choose a MIDI input (one device, or every one) and a MIDI output in Edit >
  Preferences > Audio Hardware; the status bar's MIDI In and MIDI Out lights flash as messages
  pass. Edit > MIDI > Send Test Note to MIDI Out checks the output, and Rescan MIDI Devices finds
  a device plugged in later. Nothing is opened until you choose a device (324).
- Built with the **midir** crate (MIT), its MIDI handling adapted from AbleCraft (MIT).

## 0.28.0 (2026-12-08)

### Added (ISSUES.md)
- **Installer updates:** running a newer installer updates the installed AudioCraft where it is
  (it asks first), waits for AudioCraft to be closed, keeps your desktop shortcut choice, and
  replaces the files only once all of them are written, so a failed update leaves the old
  version working; files the new version no longer has are removed. A first install can go into
  a folder you choose (321).
- **More panel columns:** up to four columns of panels on each side of the editor and three rows
  above it: drop a panel's tab on the editor's edge, or beside a group (322).

### Tests
- The save test that failed once in a parallel run now says what it found when it fails (338).

## 0.27.0 (2026-12-08)

### Added (ISSUES.md)
- **Shortcut sets:** Edit > Keyboard Shortcuts keeps your shortcuts as named sets to switch
  between, and Edit > Export / Import Shortcut Set... writes a set to a file and reads it back
  (323).
- **Graphic Equalizer:** the band sliders are AudioCraft's own vertical sliders in the theme's
  colours; double-click one to put it back flat (325).

## 0.26.0 (2026-12-08)

### Added (ISSUES.md)
- **Clip groups:** a grouped clip shows its group's number before its name, and trimming one
  clip of a group trims the others by the same amount (320).
- **Theme colours:** mute, solo, record and the blue of effect values, curves and the pan lane
  now come from the theme (the blue from its accent), and light themes get light meters
  (318, 319).

## 0.25.10 (2026-12-07)

### Fixed (ISSUES.md)
- **Double-clicking files while AudioCraft starts:** the starting AudioCraft takes files from
  the moment it begins, not only once its window is open, so a second double-click no longer
  starts a second AudioCraft (72).
- **Preferences > Video:** choosing "Other:" for the video decoder stays chosen and puts the
  cursor in the path box (336).
- **Relink Media:** Browse and Locate go through AudioCraft's own dialog wrapper (335).
- **Command Palette:** the commands are listed one per row again; the first one stood alone in
  the middle of the list (326).
- **Help window:** its command list is full-width rows with the names at the left (337).
- **Screenshots:** `--shot-dialog palette` and `--shot-dialog manual` draw the Command Palette
  and the Help text window (326).
- **Tests:** the Open Recent duplicates test checks macOS and Linux too (173).

## 0.25.9 (2026-12-07)

### Fixed (ISSUES.md)
- **Recording and playback while the interface is busy:** the input callbacks no longer wait
  on the interface; a block they can't hand over in time is kept as silence of the same length,
  so a take stays in time. Clearing the effects' tails (Stop, Play from elsewhere, scrubbing)
  now runs outside the audio engine's lock (2).
- **Long videos:** a video's sound longer than two minutes is decoded straight into place
  instead of being held twice while its parts are joined (97, 317).
- **Open Append:** the files are read in the background; the window no longer freezes while
  long files load (231).
- **Plug-in windows:** open plug-in editors no longer take the audio engine's lock on every
  frame to find their playing instance (133).
- **Effects on more than two channels:** the craft-libs effects no longer ask for memory on
  every block on multichannel audio (38).

## 0.25.8 (2026-12-07)

### Fixed (REVIEW items)
- **First VST3 use:** opening a session with a VST3 or showing a plug-in's controls no longer
  loads every installed VST3 first: the saved plug-in list remembers where each one lives, so
  only that plug-in loads, and the Plug-in Manager's folders are scanned only on Scan or Rescan
  (129).
- **Plug-in text fields:** Space types a space in a plug-in's text field (a preset name) instead
  of starting playback; elsewhere in a plug-in window it still plays and stops (131).
- **Tests:** the recording take is checked to ask for no memory while it records (178).

## 0.25.7 (2026-12-07)

### Fixed (REVIEW items)
- **Multitrack playback:** the mix no longer asks for memory on the audio thread on every block
  (track lists, read-ahead, bus inputs and clip effects are kept and reused), so busy sessions
  drop out less (24).

## 0.25.6 (2026-12-07)

### Fixed (REVIEW items)
- **Effects while playing:** no built-in effect asks for memory on the audio thread any more once
  it plays (the EQs, Phaser, reverbs, suites, convolution, FFT Filter, Click Remover, the DeNoise
  family, pitch and phase correction, the Graphic Phase Shifter): fewer dropouts under load (38,
  in part: craft-libs effects on more than two channels still do).

## 0.25.5 (2026-12-07)

### Fixed (REVIEW items)
- **Plug-in editors:** when a background editor reconnects to a new instance (a rate change, a
  rebuilt rack), the editor that was in front stays in front (132).
- **Linux cross build:** it reads the ALSA function list from the vendored crates and builds
  offline, so it works on a clean machine (169).
- **Tests:** waits for background work have a generous deadline and fail with a message when it
  passes, instead of failing at random on a busy machine or going on silently (170); tests that
  need the bundled FFmpeg are listed as ignored where it is missing instead of passing without
  running, and CI runs the installer's tests (173, in part).

## 0.25.4 (2026-12-07)

### Fixed (REVIEW items)
- **Download a free decoder:** the download is checked against the SHA-256 its publisher lists
  and installed only when it matches; it is unpacked beside the old build and replaces it whole,
  so a wrong or broken download installs nothing and the previous decoder keeps working (29).
- **Loudness Meter and Automatic Pitch Correction:** each window shows its own effect's
  readings, never another meter's or an Apply or Export run's (130).
- **Code comments:** two comments describe their own code again (315, 316, 190).

## 0.25.3 (2026-12-07)

### Fixed (REVIEW items)
- **Assistants (MCP):** an endless request line is refused at the size limit instead of filling
  memory (6); the connection limit is never passed, and a failed connection always gives its place
  back (7).
- **Tests:** the open-files listener's tests run its real code (77); tests use folders of their own
  that are removed afterwards, and old ones left by earlier runs are cleared (172).
- Item 5 (the rack's dry copy) was already fixed with item 47.

## 0.25.2 (2026-12-06)

### Fixed (REVIEW items)
- **Click Remover:** a click at the edge of a playback block is repaired before it is heard, the
  same as Apply repairs it; the effect now holds back 256 samples, which playback and Apply
  compensate (248).
- **File names that are not valid Unicode** (Linux): opening or showing such a file passes its
  name unchanged, Open Recent no longer saves it changed, and a double-click on one opens it in a
  new AudioCraft instead of handing over a name that does not exist (11, 68).

## 0.25.1 (2026-12-06)

### Fixed (REVIEW items)
- **Loudness Meter:** Integrated now gates as BS.1770 does (400 ms blocks with 75 % overlap, and
  10 LU below), so quiet passages no longer pull it down; the peak is shown as Sample Peak, what it
  measures, and its hold falls at the same speed whatever the buffer size (255).
- **Plug-in editors:** open editors no longer copy their rack, plug-in states included, every
  frame (133 in part, 254).
- **Tests:** the Clear Missing test no longer reaches the network on Windows (174).

## 0.25.0 (2026-12-06)

### Added
- **Commands:** `track.add_below`, `track.minimize`, `track.height_small`, `track.height_medium`,
  `track.height_large` (the track header's menu) and `diagnostics.scan`,
  `diagnostics.repair_all` (the Diagnostics panel): in the Command Palette, for shortcuts,
  batches and assistants (157).

### Fixed (REVIEW items)
- **Open Append:** the memory for the whole result is checked first and the result is built once,
  instead of running out of memory part-way (231, in part: the files are still read on the
  window's thread).
- **Export and Save:** Cancel is shown only while it can stop the job (116).
- **Multitrack:** sessions with many clips on a track no longer slow down every edit (fades and
  overlaps are worked out in start order) (109).

## 0.24.2 (2026-12-06)

### Fixed (REVIEW items)
- **AIFF:** audio too long for an AIFF file (4 GB) is refused with a message instead of written
  broken (16).
- **Workspaces:** a panel from a newer AudioCraft no longer resets the whole layout: only its tab
  is left out, and the saved copy of the original file is never overwritten (223).
- **Video:** re-importing a video (Convert to Rec.709) no longer mixes the old import's frames in,
  and the new import can still be cancelled (232).
- **Waveform editor:** the file's Effects Rack is no longer copied and compared every frame while
  the audio waits for it (147).
- **Security (Linux, macOS):** decoders in a folder another account can write to are never listed
  or run, and downloaded decoders are kept in a private folder (194, 76).

## 0.24.1 (2026-12-06)

### Fixed (REVIEW items, start-up, build and tests)
- **Command line:** an unknown option, an option missing its value, or `--do`/`--out` without
  `--batch` is reported with exit code 2 instead of being opened as a file or ignored (177);
  `--probe-plugin` needs a plug-in name and shuts the plug-in hosts down properly (176).
- **Builds:** a newer bundled FFmpeg of the same size now replaces the old copy in the build
  folder, on Linux and macOS too (180); the Windows installer's build stops on an unreadable file
  instead of packing it empty (167).
- **CI:** when clippy cannot run, the review report says so and the job fails, instead of
  reporting no findings (175).
- **Tests:** environment changes are put back even when a test fails (171); the golden-file switch
  names the file it rewrites (181); the decoder search order is tested on the real code (199).

## 0.24.0 (2026-12-06)

### Added
- **Commands:** `rack.apply` (Effects > Apply Effects Rack), `rack.copy_effects`,
  `rack.cut_effects`, `rack.paste_effects` and `rack.remove_effects`: the Effects Rack's own
  actions can be run from the Command Palette, bound to keys and used in batches (257).

### Fixed (REVIEW items, effects)
- **Speech (Linux, macOS):** text starting with `-` is spoken, never read as an option, and flite
  is given the text as text (10, 245); a failed generation leaves no temporary file (134).
- **Pitch and stretch:** a huge shift or stretch (`--batch --do process.pitch=-500`) is refused
  instead of ending the program (127).
- **Reverb:** Studio and Surround Reverb keep their early reflections at 176.4 and 192 kHz (250);
  the convolution reverb no longer keeps a copy of the same room per unknown room number (251).
- **Graphic EQ:** a band automated through 0 dB no longer rebuilds the EQ with a click (249).
- **Automatic Phase Correction:** a selection too short to measure is left as it is instead of
  moving the right channel by 5 ms (263).
- **DeNoise:** its note names the delay it really adds (75 ms at 48 kHz) (256).

## 0.23.16 (2026-12-06)

### Fixed (REVIEW items, files)
- **Export:** "Include markers and other metadata" now writes markers into WAV files as cue
  points with their names (regions with their lengths), the session's markers for a mixdown
  (114); a WAV that metadata would take past 4 GB is refused instead of written damaged, and a
  float WAV over 4 GB keeps its RF64 header (54, 17).
- **Markers:** a marker CSV round trip keeps names with line breaks and a marker called "Name"
  (267), and a length that is not a number becomes 0 (265).
- **Sessions:** a session file over 256 MB is refused unread (110); closing asks about a session
  with effects or a bus even without clips (115); relinking to a file that is already open uses
  that file (112).
- **Robustness:** a damaged waveform cache file can no longer make AudioCraft reserve gigabytes
  (56); a very tall video's thumbnails stay small (37); a WAV is taken for Broadcast Wave only when
  it has the chunk (62); Open Recent keeps its good entries when one is damaged, and a list that
  could not be read is never overwritten (233); quitting never wipes another AudioCraft's
  hand-over record (71).

## 0.23.15 (2026-12-06)

### Fixed (REVIEW items, interface)
- **Multitrack:** dragging a clip below the last track makes one new track, removed again if the
  clip leaves it (140); "Add Stereo Track Below" adds a fresh stereo track instead of a copy of
  the clicked one (152); Delete Track from the track header works as Edit > Delete Track and
  forgets what pointed at the removed track (153); session commands with no session open say so
  instead of making an empty session (156).
- **Speed:** the Properties panel no longer scans the whole file every frame (146); Statistics and
  Frequency Analysis wait for a selection drag to end (148); the Diagnostics click scan stays quick
  on loud noisy audio (149); free disk space is asked off the window's thread, so a dropped
  network share no longer freezes it (151); long names are shortened with far fewer measures (154).
- **Media Browser:** the current drive is listed once, and picking a drive opens it (155).

## 0.23.14 (2026-12-06)

### Fixed (REVIEW items: MCP and opening files from outside)
- **Assistants (MCP):** times stop at the time fields' limit (33); the command palette is never
  available and the commands that rewrite preferences count as changes (86); slow connections
  can no longer fill every slot, and a connection over the limit is told so (87); a refusal is
  read back by the client instead of a reset connection (90); the Bearer scheme is read in any
  case (217); a clip given with the Master or the file is refused (88); the stdio bridge answers
  a failed batch (89); notifications never wait for Allow (91); an automation lane whose effect
  was replaced is made afresh (210); the 65th edit held during a drag is refused instead of run
  first (213); answers name the times stored (215); racks take up to 64 effects (216).
- **Opening files from outside:** a slow local program can no longer hold the hand-over, and a
  start that gave up never has its files opened twice (28, 74); the running AudioCraft proves it
  is itself (66) and its answer is read through a small window (67); a newer AudioCraft no longer
  takes the files from an older window still open (72, in part); more than 256 files open in the
  new start instead of vanishing (73); only full paths are taken (198); a failing listener no
  longer spins a core (75).
- **Security:** access tokens come from the system's random source (9); macOS searches a
  bundle's Resources only inside an .app (196); a decoder path must be a full path (197).
- **Tests:** the test of an FFmpeg on PATH that doesn't run uses a real program that fails
  instead of a text file named ffmpeg.exe, which made Windows show an "Unsupported 16-bit
  application" window during the tests.

## 0.23.13 (2026-12-06)

### Fixed (REVIEW items 290-314, the review of the fourth fix batch)
- **Automation:** a moving lane no longer copies the effect or allocates memory on the audio
  thread, also for effects that must be rebuilt (EQ bands, curve points) (295, 22); a build that
  arrives after a rate change or a newer edit is not used (310); a lane put in another's place
  is applied (298); on a loop, effect lanes follow the loop as its audio does (309).
- **Playback:** a short hold of the engine by the interface no longer drops a block, and a block
  that is dropped no longer shifts a recording (303); a lost microphone or extra input no longer
  stops playback or reopens the output (297); a Multitrack recording with a latent effect lands
  in time (302); scrubbing with a latent effect plays at once (296).
- **Effects:** a part-wet rack no longer plays old dry sound after Stop (304); the dry lines and
  the monitor queue are made ahead, never in the audio callbacks (294, 293); FFT Filter points
  stay within -60..+20 dB (292).
- **Sessions:** Export, Mixdown and Bounce wait until a session's media have loaded instead of
  writing silence (291); a replaced session's failed media no longer opens Relink Media over the
  new one (306); opening a session keeps the file on screen in the Waveform editor (307); M in
  Multitrack is an undo step (290); the assistant can't place a file still loading (308).
- **Files:** a write to another spelling of an open file is caught even when its first lookup
  failed (299); an FFmpeg on PATH that doesn't run is never chosen (300).
- **Installer:** a damaged uninstall list can't reach outside the install folder (313); an
  install folder ending in a backslash uninstalls (314).
- **CI and tests:** the fix-list issue updates again (305); two tests that could not fail now can
  (311, 312); doc comments are back on their own items (301).

## 0.23.12 (2026-12-06)

### Fixed (REVIEW items, audio engine)
- **Playback start:** with a high-latency effect (a linear-phase EQ, a look-ahead plug-in) in
  Multitrack, the delay-compensation read-ahead is fed over the first blocks instead of all in
  the first one: playback starts a moment later instead of with a dropout (25).
- **Input monitoring:** the monitored input no longer piles up when no output takes it (18); the
  input, monitor, scope and extra-output buffers are made in advance, so the audio callbacks no
  longer allocate memory as they fill (19, 57, 188).
- **Effects:** clip effects follow a change of the sample rate (44); a part-wet effect whose
  latency changes in its own window keeps its dry sound in step (52).
- **Automation:** long written lanes are looked up by halving instead of from the start on every
  sample, and the master automation once per frame (51).
- **Devices:** an input whose widest format is 64-bit float opens (53); notes about extra
  devices that could not open no longer repeat, and input notes no longer vanish when the output
  restarts (59).

## 0.23.11 (2026-12-05)

### Fixed (REVIEW items, crash hardening)
- **Playback:** a loop shorter than one sample no longer freezes the audio (20); a sound card that
  reports no channels no longer stops it (60).
- **Files:** a file stating a sample rate of 0 Hz is refused with a message (21); audio with no
  channels can be converted and appended without a crash (61, 113).
- **Effects:** an empty curve in a curve editor opens as the flat default (121); the EQ, the
  Leveler graph and stepped number fields stay within their ranges whatever a session file holds
  (128, 39, 266); a plug-in with a reversed or missing parameter range no longer crashes Generic
  Controls or the assistant (246, 214); Apply in the Effects Rack with a selection past the end of
  the file does nothing instead of crashing (253).
- **Spectral and pitch displays:** files below 80 Hz show and zoom without a crash (40).
- **Imports:** a file whose reading fails unexpectedly is reported instead of waiting for ever
  (102); when the system refuses a new thread, that file (or video, or relink search) ends with
  a message instead of closing AudioCraft (237); a worker failing in a multi-core job is reported
  at its cause (58).
- **Workspaces:** a workspaces file with the largest possible ids no longer crashes undocking (235).
- Clippy reports no warnings; `url` and `pin-project-lite` are current (12, 13); smaller tidying
  (190, 200).

## 0.23.10 (2026-12-05)

### Fixed (REVIEW items, next batch)
- **Input monitoring** at another input rate than the output's keeps its pitch, without gaps: a
  44.1 kHz microphone heard through a 48 kHz output no longer sounds 1.5 semitones high (45).
- **Undo:** a file's markers are part of its undo history (a marker added, moved or removed in the
  Waveform editor can be undone, and Undo of an edit brings its markers back) (138).
- **Settings:** one bad entry in a list setting (a shortcut override) keeps every other entry
  (220, 111, 150).
- **Memory:** a spectral edit checks the memory it needs first instead of ending the program (126).
- **Sessions:** New Session into a folder that can't be made closes the old session's media too
  (219, 117).
- **Command line (Windows):** `audiocraft --version`, `--help`, `--list-commands`,
  `--inspect-session` and `--batch` print in the console they were started from (163).
- **Packages:** every package carries THIRD-PARTY-LICENSES.txt with every crate's licence and the
  vendored notices (168); the AppImage tools' source, hashes and the runtime's parts (libfuse is
  LGPL 2.1) are recorded, checked before every build and shipped in the AppImage (179); the macOS
  bundle no longer offers "Open With" for files it can't receive yet (164, in part).

## 0.23.9 (2026-12-05)

### Fixed (REVIEW items, next batch)
- **Bounce** takes the track as it sounds itself: a track routed to a bus is no longer bounced as
  silence, and the Master's effects and fader are not baked in (100).
- **Files you are editing stay open** when another session opens: only the files a session
  brought in close with it (259). **The Batch Processor never writes over a file** (an input,
  an open file, an earlier output): it picks a free name (262). **A failed or cancelled video
  export keeps the old file** (36).
- **Opening large or damaged files:** a WAV's metadata is read without reading the whole file
  again, off the interface thread (14); a header claiming a huge length, or a video claiming an
  absurd length or sound rate, no longer sizes huge allocations (55, 96, 230); a video's sound is
  imported without a second full copy, after a memory check (97).
- **Sessions:** native sessions write media beside them as `./name`, so a copied project plays its
  own media (95).
- **Settings:** an exported settings file carries no access token and no hand-over file, and an
  import takes effect at once instead of being written over (108); a settings file that can't be
  read is never replaced with defaults (220, in part). **MP3/AAC export finds FFmpeg** wherever
  video import finds it (195).

## 0.23.8 (2026-12-05)

### Fixed (the heavier REVIEW items)
- **Automation never builds effects on the audio thread (22):** automated settings are set in
  place, without copying the rack every block; an effect that can't take a new value in place
  gets a new processor from a helper thread, whose settings the playing one takes over. Long
  automation ramps no longer cause dropouts that grew with the rack.
- **Opening a session no longer freezes the window (105):** its media decode in the background
  and their clips sound as each file arrives; at most two files decode at once, so the memory
  check means something (103).
- **Bounce runs in the background (236)** with progress and Cancel, and places its track when
  done. **Mixdowns and exports check the memory first (32)** instead of ending the program.
- **Sound:** a rack Mix below 100 % over an effect with latency no longer comb-filters (47);
  looping a Multitrack range with latent effects plays the loop's start after each wrap, not
  what follows its end (46); the output never waits long for the interface: if it must, it
  fades out instead of clicking (2, in part).

## 0.23.7 (2026-12-05)

### Fixed (REVIEW items still open, third batch)
- **Effect settings:** a Phaser's negative feedback and an Analog Delay at 0.97 survive opening
  a session (184); a reverb damping, mix, width or compressor ratio from a file or an automation
  lane is kept safe (185, 243); list settings (Graphic EQ bands, notch frequencies, curve points)
  get their real ranges for automation and assistants (124).
- **Effects in time:** the FFT Filter and Automatic Pitch Correction report all of their delay,
  so Apply, track alignment and part-wet mixing line up (241, 242); Automatic Phase Correction
  crossfades when its measured lag changes instead of clicking (247).
- **Effects Rack:** an effect's automation follows it when it is moved, removed, cut, pasted or
  replaced by a preset (119); Apply keeps bypassed effects it did not apply (239); opening an
  older Graphic Phase Shifter setting no longer changes its sound (252).
- **Editing:** Delete Silence and Diagnostics' Delete All cut every pause in one pass instead of
  copying the file once per pause (144); Fade and Gain Envelope no longer sort the curve for every
  sample (145); Diagnostics' results never act on another file or an edited one (136); the
  metronome and session markers are part of Undo (138, in part).
- **Reveal in Explorer** works for paths with spaces and commas, and the system's opener runs by
  its full path (264).
- **Installer:** uninstalling removes only what was installed (never your own files in the
  folder), from the folder it was installed to, and the folder only once it is empty (160, 161);
  the installer script packs the release it just built (CARGO_TARGET_DIR) and checks FFmpeg's
  hash (166).

## 0.23.6 (2026-12-05)

### Fixed (REVIEW items still open, second batch)
- **Safety:** tokens are kept in files only this account can read on Linux and macOS (27);
  opening a session never contacts a network server its media names unless the session came
  from that server (35); PowerShell, curl, tar and the installer's helpers run from the system
  folder, never a copy beside AudioCraft (135, 162, 193); a development build no longer looks for
  FFmpeg in the working folder (192).
- **Decoders:** testing a program that never answers stops after 5 seconds (70); a download
  that stalls ends by itself and can be cancelled, and follows only https (69); a finished
  download no longer overrides the decoder chosen afterwards (64).
- **AI assistants (MCP):** the Allow window lists every change of a batch, says when a change
  can't be undone, and names the tracks; a change whose track moved while waiting is refused
  (30, 85, 212). Recording and saving workspaces need the Edit level; opening another program,
  Preferences or the plug-in manager is never allowed; trimming and bouncing are no longer
  "navigation" (31, 204, 205). "Allow all" ends when the level or confirmation setting changes
  (208). Assistant edits never replace a window the person is filling in, keep the person's
  selection, track and rack window, change nothing when an argument is wrong, refuse unknown
  arguments and files at another sample rate, answer the value really stored, and add no undo
  step when they change nothing (206, 207, 211, 84, 82, 83, 201, 81). Requests a client gave up
  on never run; edits held during a drag run once, and not after MCP is turned off; the server
  restarts after a settings change (80, 79, 209, 78). Automation curves never play outside their
  range (203).
- **Builds:** CI actions and the toolchain are pinned, no build runs next to a write token (165).

## 0.23.5 (2026-12-05)

### Fixed (REVIEW items still open, first batch)
- **Sound output:** a NaN or infinite sample never reaches the sound card, and every sample is
  limited to a safe level (48); a disconnected sound device is noticed, reopened and reported,
  and a recording through it keeps what was recorded (42); switching to a device at another rate
  rebuilds every effect for it (43); reverb and delay tails no longer slow the computer down as
  they fade (50); the audio threads never wait on the window's drawing (49).
- **Effects while playing:** an effect change no longer gaps a part-wet slot's dry sound (23);
  automation never rebuilds plug-ins on the audio thread after a rate change (186); a plug-in
  reporting an absurd latency is ignored instead of sizing huge buffers (187).
- **Automation (found by tests that were never built, 158):** Mute and rack-power lanes honour
  Hold keyframes; a step reads its new value at its own time; automation ranges stay inside each
  setting's safe limits.
- **Sessions:** a wrongly typed value refuses the session instead of being read as a default;
  settings this version doesn't know are listed when it opens (222, 92); gains from a file are
  kept in range (225); .sesx keeps each effect's Mix (226); new clip groups never merge with old
  ones after reopening (227); missing media no clip uses gets no placeholder, and placeholders are
  tiny (224); Insert Files waits for a file to finish decoding before placing it (228); backups
  are always written inside the Backups folder (229).
- **Editing:** Markers panel edits mark the session changed and can be undone (137); showing the
  Properties panel no longer changes a track's height or a clip's gain (139); the Rack Effect
  window follows its track when tracks are removed or moved (141); keyframe selections never
  carry over an undo or another session, where Delete removed the wrong points (142, 261); Auto
  Heal that can't heal changes nothing, and only runs in the Waveform editor (260).
- **Tests and releases:** the tests pass on Linux and CI runs them all (4); a release is
  published only when the tests pass (159); a check reports source files nothing builds (158).

## 0.23.4 (2026-12-05)

### Fixed (REVIEW items 283-289, the review of the third fix batch)
- **.sesx keeps clip groups:** each grouped clip carries AudioCraft's own
  `<audiocraftClipGroup>` element (other programs ignore it), so groups come back on reopening
  instead of being dropped without a word (284).
- **Opening files never waits on the disk:** a file's disk identity is looked up by the import
  worker, not on the interface thread, so opening a file on a slow share no longer freezes the
  window (283). The write guards ask again about the open files on the target's own volume, so
  a file another program replaced is still protected, and never ask about other volumes (289).
- **Saving a file open twice:** saving one entry marks the other entry for the same disk file
  changed and says so (285).
- **Renders leave the session alone:** Export, mixdown, Bounce, the video's mix and Apply take
  open plug-in editors' states into a copy, so they no longer change the racks or mark the
  session changed (286).
- **FFmpeg trust:** every link of a chain is checked, not only the first and the last (287).
- The FFmpeg trust test no longer passes by skipping itself (288).

## 0.23.3 (2026-12-05)

### Fixed (the automated review's fix list for commit `c11a004`)
- Eleven loops that walked a channel by index are iterator loops (the preview player, the
  playback engine, Automatic Phase Correction, the waveform drawing, and tests); one
  needless `if ... { return true } false` is a plain expression. Clippy reports nothing.
- The five "unmaintained" notices (chrono, ttf-parser, zbus_names, zvariant, zvariant_derive)
  come through craft-libs, egui and winit and stay until those move.

## 0.23.2 (2026-12-04)

### Fixed (REVIEW items 268-282, the review of the second fix batch)
- **Recording:** after a gap, owed silence is written a chunk at a time by moving on, never
  sample by sample in the input callback, and every channel gets its share of the pool (268).
  The ready pool is capped at 192 MiB besides 20 s, never doubled by two fillers, and Record
  says when memory is short instead of failing (269). The pool helper starts checked and ends
  with its own take (270).
- **FFmpeg:** Homebrew's `ffmpeg` (a link into its Cellar) is trusted again when the link, the
  file it leads to and their folders pass the owner and permission rules (271). The bundled
  copy's own folder is the program's, given to the search, not the running test's (272).
- **Plug-in editors:** swapping two copies of one plug-in moves each running instance with its
  slot (274); rack presets are new instances (275); Save finds a moved editor's slot before
  storing its state (276); Copy and Cut no longer mark the session changed (278); Apply,
  exports, Bounce and the video export's mix render what open editors hold (279).
- **Saving:** Ctrl+S on a file that is open a second time under another spelling saves again
  (277). The write guards look up only the target on disk, once, and compare it with the
  identity each open file keeps, so an offline share never holds up a save (280); the rule is
  in docs/PATHS-AND-RECENT.md P2 with its test (282).
- **.sesx:** clip groups no longer open the compatibility window, and a conversion keeps them
  (273).
- Tests that could not fail now can (281).

### Fixed (the automated review's fix list, commit `e34bf57`)
- **Dependencies:** `url` 2.5.9 (RUSTSEC-2026-0592, a stack overflow on nested `blob:` URLs),
  with `form_urlencoded` 1.2.3, which it needs; `pin-project-lite` 0.2.19 (0.2.16 to 0.2.18
  are yanked). Each was checked against its crates.io checksum before vendoring. The
  "unmaintained" notices (chrono, ttf-parser, zbus_names, zvariant) come through egui, winit and
  the file dialogs and need those projects to move first.
- **Lints:** `cargo clippy --all-targets` reports nothing. Comparisons that must treat NaN as
  "not above" say so with `partial_cmp`; constant-bound clamps use `clamp`; index loops are
  iterator loops (one input-peak update now skips a channel past the list instead of
  panicking); long tuple types have names; settings built in tests are struct literals. The
  Windows-only file-association code no longer shows as unused on Linux, and an ordered
  `drop` that only matters on Windows is marked. Functions that take many settings keep them,
  marked like the project's other such functions.

## 0.23.1 (2026-12-03)

### Fixed
- **The release installer bundles FFmpeg again.** `vendor/ffmpeg/bin` is not in git (the exe is
  138 MB), so builds from a clean checkout went without it. The Windows build workflow now
  downloads the pinned BtbN build named in `vendor/ffmpeg/NOTICE.md` and checks the archive's and
  the executable's SHA-256 before building the installer. Because BtbN prunes old daily releases,
  the first run keeps a copy in this repo's pre-release `ffmpeg-N-129166-gae9f4540cb`, and later
  runs download it from there.
- **macOS: no more Linux decoders on offer.** Preferences > Video > Download a free decoder
  listed the Linux FFmpeg builds on macOS, which cannot run there. macOS now offers no download
  and points to Homebrew, and the decoder search also looks in Homebrew's folders
  (`/opt/homebrew/bin`, `/usr/local/bin`), which a Finder-started app does not have on its PATH.
- Corrected the ffmpeg.exe size noted in `build-files.txt`.
- README: the bundled FFmpeg is Windows-only; macOS and Linux users install it themselves.

### Changed
- **Per-branch review:** the Review workflow runs on every branch. Each branch gets its own
  fix-list issue, "Automated review: fix list (<branch>)", so other branches cannot overwrite
  main's. The existing issue is renamed to "... (main)" on main's next run. When a branch is
  deleted, its issue is closed but kept.

## 0.23.0 (2026-12-02)

### Changed
- **Relink Media goes through the import queue** (rule P5 in docs/PATHS-AND-RECENT.md). It
  no longer replaces file entries directly or decodes on the main thread:
  - each relink is read on a worker, the length check included;
  - the audio is swapped into the same entry when it arrives, keeping the file's id (its
    clips), effects rack and markers;
  - an arriving result is used only if it is the path asked for last, for the session still
    open.
- Relinking a file with unsaved changes is refused ("save or close it first"). Only offline
  or unchanged files can be relinked.
- The Relink window belongs to the session it was opened for.

### Fixed
- Relinking an open file that wasn't offline ("List all session files") threw away its
  unsaved edits, history, markers and effects rack, with no undo.
- The Relink window kept the old session's rows after another session opened, and could load
  audio into the old session's placeholders.
- "N file(s) still offline" counted other sessions' placeholders, so "All media found" might
  never appear.
- A second search un-linked rows already fixed, and pressing Relink could replace a file
  picked by hand.
- A background import could overwrite a relink made after it started.
- Relinking many long files froze the window ("Not responding").
- A session reusing a placeholder still offline from an earlier session got silent clips with
  no notice and no Relink prompt.
- A file that exists but can't be decoded was reported as "could not be found". The decode
  error is now shown.
- A search that stopped at its 400,000-entry limit said "None found". It now says it stopped
  early.

## 0.22.3 (2026-12-02)

### Fixed
- Relink Media could attach one file's search results to another file. Results were matched
  to rows by position, and "List all session files" rebuilt the rows during a search. Results
  now carry their file, and that checkbox is locked while a search runs.
- A Clear Missing check was dropped silently on any save or open, leaving "Looking for
  missing sessions..." in the status bar. Saving the session already at the top also made a
  waiting "Remove 2" say the list had changed. Open Recent now counts a change only when its
  entries or their order really change, and a check whose list changed says so.
- Relink could search only E:\ without its folders when the session and its first media file
  sat at the drive root. It now starts in the first media folder that is no bare root,
  offline files' folders first (E:\Audio).
- A Relink search whose worker died kept its spinner going and Search disabled. It now ends
  with a message. Clear Missing's busy mark is let go however its worker ends.

## 0.22.2 (2026-12-02)

### Fixed
- Clear Missing could list sessions on an unmounted Linux drive, because its fstab mount
  point (/mnt/usb) stays behind as an empty folder. An entry whose folder is empty now
  stays.
- Relink Media could still search a whole drive when the session itself was saved at a drive
  root (E:\song.sesx). It now starts in the first media file's folder. When nothing but roots
  is there, it searches that root's own files only.
- Clear Recent, Remove from List and automatic removals didn't count as changes to Open
  Recent, so a running Clear Missing could offer entries already gone ("Took 0"). Every
  change now counts, and lets a running check go.
- Confirming Clear Missing used an answer that could be minutes old: a session restored
  meanwhile was taken out anyway. Each file is now looked at again (on a worker) when you
  confirm.
- Each click on Clear Missing while a share hung started another blocked thread. Only one
  check runs at a time; a click meanwhile says so.

## 0.22.1 (2026-12-02)

### Fixed
- Clear Missing removed the entries of an unplugged drive: a missing drive letter or an
  unmounted volume looks like a deleted file. An entry now counts as missing only when its
  own folder answers that it is there and the file isn't in it. The entries found are listed
  for you to confirm (Remove N, or Cancel) before any is taken out.
- One check stuck on a network kept Clear Missing disabled for the rest of the run. A new
  click now replaces it.
- A project copied to another drive still played the original's media. New saves write media
  beside the session as "./rain.wav", which is never taken for an older save's stand-in.
- Relink Media could start searching at C:\ or /, walking the whole drive. When the only
  folder shared with the media is a drive root, it starts in the session's folder.
- A .sesx stores paths with "/", so finding the open file for one asked the disk on the main
  thread (and added a duplicate Offline copy when the share was offline). A slash-only
  difference now counts as the same spelling.
- File > Open Recent > Clear Recent wrote recent.json even from a screenshot or test run.
- Comments that still described automatic removal, or one comparison for every same-file
  question, now match rules R2 and P1/P2.

## 0.22.0 (2026-12-02)

### Changed
- **Open Recent no longer guesses whether a session is gone for good.** Earlier versions
  decided between "deleted" and "on an unplugged drive or offline share" by looking at the
  folders above it, at mount points and at where drives are mounted, on background threads.
  Each review found another platform case where that guess was wrong. Now (rule R2 in
  docs/PATHS-AND-RECENT.md):
  - an entry leaves the list by itself only when its file was read and is no session;
  - any other failure keeps it, and the message saying it couldn't be opened has a
    **Remove from List** button;
  - **File > Open Recent > Clear Missing** takes out every entry whose file is confirmed not
    there. It checks in the background, keeps what it can't tell, and takes nothing out if
    the list changed meanwhile.

  The folder walk, the mount detection, the per-failure background checks and the .xml
  check when the menu opens are gone, and with them the bugs they kept bringing:
  - entries of a drive unmounted under /mnt/<name> were removed;
  - a parent folder that couldn't be looked up counted as "gone";
  - a session just saved could be removed by an older check;
  - a stuck check left its bookkeeping growing for the rest of the run.

### Fixed
- A copied project (C:/proj → C:/proj-copy) played the original folder's media. A bare media
  name is a stand-in from an older save only where no relative path reaches the saved
  absolute path (another drive or share), so a copy, and Audition's bare names, keep their
  own media (rule P3).
- The "is this session already open?" check could freeze on an offline share. It now compares
  path text only (rule R3).
- On ReFS, the 64-bit file index used to tell files apart isn't unique. The full 128-bit file
  id is used (rule P2).
- Saving a session under the name ".wav" gave ".wav.sesx". It now gives "Untitled.sesx".
- Relink Media opened with an empty search folder when the offline media was on another
  drive. It now starts in the session's folder.

## 0.21.8 (2026-12-02)

Each fix below starts from a rule in docs/PATHS-AND-RECENT.md (R2 rewritten; P3 and P4 new),
and each has a case in src/tests_rules.rs.

### Changed
- **R2: Open Recent decides from the load's own error.** A clear error decides at once,
  without the disk:
  - Windows "file not found": the file is gone;
  - a drive not ready, a network error or a timeout: the entry is kept;
  - read but no session, or a folder now has the name: no session.

  Only an unclear "not found" (a deleted project folder, or an unplugged drive?) has its
  folders looked at, on a worker. That look stops at mount points and at the places drives
  are mounted.

### Fixed
- On macOS and Linux, the sessions of an unplugged external drive (/Volumes/Ext/…,
  /media/<user>/…, /mnt/…) were removed from Open Recent. A Windows folder mount point did
  the same.
- A session on an offline share could freeze the window for several network timeouts after
  its load had failed.
- A recent entry that is now a folder was never removed.
- A reopened .sesx could play the wrong file. Media on another drive was saved with its bare
  name as relativePath, and an unrelated kick.wav beside the session won on loading. Such
  media now gets an empty relativePath, and older saves' stand-in names come after the
  absolute path. A `\\?\` prefix no longer hides the relative path.
- Ctrl+S on Song.sesx.sesx repaired the name to Song.sesx and wrote over a different
  Song.sesx there. Save As had the same gap when it cleaned the name the dialog confirmed.
  Such a save now picks a free name ("Song (2).sesx") and says so.
- Saving as ".sesx" gave ".sesx.sesx", and "xyz." gave "xyz..sesx".

## 0.21.7 (2026-12-02)

This round brings the code in line with the written rules (docs/PATHS-AND-RECENT.md). The
rules were tightened where the review showed them unsafe, and each case has a test in
src/tests_rules.rs.

### Changed
- **P2, identity.** When canonical paths can't be found, the files' real identity decides
  (volume serial and file index on Windows, device and inode on Unix), never their size and
  times. When nothing can tell, the answer is "different": a file is never written over,
  deleted or played on a guess.
- **R2, Open Recent.** The decision comes from the error the load itself got; the file is no
  longer opened a second time. "Not found" counts as gone when any folder above the file,
  below its drive or share root, is still there.
- **R3.** The doc now names the one disk look before loading: whether the entry is the open
  session.

### Fixed
- A file locked by a virus scanner could still lose its Open Recent entry if the lock was
  released before the second look.
- A session whose whole project folder was deleted never left Open Recent, so its error came
  back on every start-up.
- Where canonical paths can't be found, two copies with the same size and times (cp -p) were
  taken for one file. Two files that couldn't be looked up were taken for one on their text
  alone.
- After the Save Changes question, a session on an offline share was reported "no longer
  there" after a disk check that could freeze the window. The load is now tried, and its
  error is reported.
- Videos dropped along with a session that didn't open counted as "not opened" while they
  were still importing.
- Importing a restored audio file again left its clips silent (fixed for videos in 0.21.6).
  Its Offline placeholder is now filled.

## 0.21.6 (2026-12-02)

The rules for paths and Open Recent are now written down once
(`docs/PATHS-AND-RECENT.md`). Each rule is one function, and `src/tests_rules.rs` tests each
case found so far with temporary files. This batch was fixed against those tests.

### Changed
- **Paths (rules P1, P2).** Lists compare text (`same_path`). Anything that acts on a file
  (the open file for a path, what a save may write over, the session asked for) asks
  `same_file`:
  - spelled the same: the same file;
  - different text: different files;
  - otherwise the disk decides: canonical paths first, then the files' details when those
    can't be found, then the text.
- **Open Recent (rules R2, R3).** An entry leaves only when its file is gone while its folder
  is there, or is readable but no session. An offline share, a locked file or access denied
  keep it. Opening an entry goes straight to the session loader.

### Fixed
- A failed open removed the newest Open Recent entry for good, even when its share was just
  offline or a virus scanner held the file.
- Open Recent clicks still looked at the disk on the main thread, and a deleted .xml entry was
  imported as audio (clearing the Video panel). It now goes to the session loader, which says
  so and removes the entry.
- On a case-sensitive folder, kick.WAV and kick.wav were taken for one open file (clips played
  the wrong audio, and a save could write over the wrong file). The same happened for ".."
  through a junction.
- Importing a missing video again kept its silent Offline placeholder. The placeholder is now
  filled with the decoded sound.
- Where canonical paths can't be found (RAM disks, subst drives, some network file systems),
  every session save added "Song (2).wav", "Song (3).wav"…
- A deleted session opened after the Save Changes question stayed in Open Recent.
- Importing a video again set only part of the Files panel's selection.

## 0.21.5 (2026-12-02)

### Changed
- **Two questions about paths, answered two ways.** Finding an open file or a list entry
  compares the paths as text (now with ".." resolved and a `\\?\` prefix read as the plain
  path). Deciding what to overwrite or delete asks the disk whenever the two paths are spelled
  differently. Only the files of the save are looked up, so it stays quick.

### Fixed
- On a case-sensitive volume, a session save could replace and then delete an unrelated
  "kick.wav" when the edited source was "kick.WAV".
- "F:\a\b\..\rain.wav" and "F:\a\rain.wav" (or "\\?\C:\x" and "C:\x") could load one source
  twice.
- With "Open the last session on start-up" on, a first entry that could not be opened (a
  deleted file, an .xml that is no session) failed again on every launch. A session that can't
  be opened now leaves Open Recent.
- Saving a session read up to 256 KB of the .xml just written, on the main thread, to add it
  to Open Recent. It is now added by its name.
- Clicking an Open Recent entry on an offline network share froze the window while the file
  was checked. The entry is now opened directly, and a failed load says so.
- Importing a video again removed its open sound file without a word: unsaved edits were lost,
  and the session's clips pointed at a file no longer open. The open file now stays as it is.

## 0.21.4 (2026-12-02)

Two causes fixed at their root, instead of case by case.

### Changed
- **One path comparison everywhere.** Whether two paths are the same file is now asked one way:
  as text, ignoring letter case (Windows, macOS) and slash direction (Windows), never touching
  the disk. Open Recent, the session save's file names and finding an open file by its path
  all use it.
- **Backups are this save's own.** Each session save's staging and backup files carry a mark
  unique across runs (the process, the time and a count). A name already there is never
  written over, and a failed save puts back only the backups it made itself.

### Fixed
- A later run (Windows reuses process ids) could overwrite and then delete a backup an
  earlier failed save had said to recover. A rollback could also move another save's leftover
  into place.
- Every session save could freeze the window while Open Recent looked up its entries on disk
  (an offline network share waited for its timeout).
- A deleted .xml counted as a session: opening it with a session beside it failed and left
  the session unopened. A file that is not there is no session; one there but locked still
  counts.
- Open Recent's background check could remove a session saved over that .xml while it ran.
  An entry added since the check began stays.
- The check's result showed only after the mouse moved. It now shows at once.
- Duplicates already in the saved recent list were never merged. They are merged on loading.
- Opening a session could load a source a second time when its path differed only in case or
  slashes.
- With "Open the last session on start-up" on, start-up could hang on an offline network drive
  while looking through the recent list. Only the newest entry is tried; loading says so when
  it is not there.

## 0.21.3 (2026-12-02)

### Fixed
- A second session save could delete the audio an earlier failed save's message said to
  recover. Backup names were the same for every save in one run, so the next save took that
  file for its own backup. Each save's staging and backup files now carry its own number, and
  a save deletes or puts back only the backups it made.
- An .xml file that could not be read at that moment still counted as "not a session" when
  opening it or adding it to Open Recent (a Mix.xml just saved while Defender held it never
  appeared). It now counts as a session there.
- Opening the File menu could freeze the window while Open Recent's .xml entries were read
  from a slow network share. The check now runs in the background.
- Open Recent could list one session twice when its path was written two ways
  ("F:\Music\Song.sesx" and "f:/music/song.sesx").

## 0.21.2 (2026-12-02)

### Fixed
- A .sesx session could stay marked unsaved after saving. The save renames the session after
  its file, and the name is part of the check for changes. A Save As to a new name, or an
  Audition file whose inner name differs from its file name, left it looking edited for good
  (asking on close, counted as not saved by Save All). The check now compares with the
  session as named after the save.
- Open Recent could still drop an .xml entry for good when the file was there but couldn't be
  read at that moment (locked, access denied, a network error). Such an entry now stays; only
  one read and found not to be a session goes.
- A brief file lock (Windows Defender looking at a new WAV) could fail a whole session save.
  The sources and their backups now move with the same retrying rename as the session file.
- A failed save that could not put a replaced WAV back left it under its backup name, unsaid.
  The error now names the file and where its audio is.
- An edited source whose file is "Song.WAV" was saved as "Song (2).wav" on every session save.
  Paths are now compared as the file system does, so it replaces itself.

## 0.21.1 (2026-12-02)

### Fixed
- A .sesx save waiting at the compatibility question could apply to another session. Opening
  or making another session meanwhile, then clicking Save, gave the new session the first
  one's file (a later Ctrl+S overwrote it). The question now goes with its session.
- Edits made while that question waited were marked saved but were not in the file. The
  session now still asks to be saved after them.
- A WAV that appeared at a source's new name while the question waited was overwritten
  without asking. The save now stops and says so.
- A source that could not be put in place (a locked file) still counted the save as done,
  leaving the session pointing at a missing file. Sources now go into place before the session
  file, with the files they replace kept aside. Any failure puts every file back, and nothing
  counts as saved (Save All reports it as not saved).
- After a session save wrote a source to a new WAV, its tab kept the old name
  ("song.mp3" for "song.wav").
- "Save as AudioCraft Session…" overwrote an existing .acsession without asking, and set the
  new path before the save had succeeded. It now asks, and the path changes only on success.
- Open Recent no longer reads every .xml entry at start-up. An entry on an unplugged drive was
  dropped for good, and network shares slowed the start. The .xml entries are checked once,
  when the menu opens; one that can't be read stays.
- Save All could count a file as saved because an unrelated export was running.
- Trimming the left edge of a sped-up or slowed-down clip stopped at the wrong place (past
  the audio's start, or short of it).
- On clips narrower than about 14 px, a drag near the right edge trimmed the left edge. The
  nearer edge is now taken.

## 0.21.0 (2026-12-02)

### Changed
- The track headers' width is grabbed at the headers' right end, over the tracks' level
  meters, and no longer reaches into the clips. A clip starting at zero can be trimmed from
  its left edge. A click there still picks the track; a double-click still resets the width.
- A clip edge that can be trimmed shows a bracket enclosing the clip: "[" on its left edge,
  "]" on its right, while hovered and while trimming. Where two clips touch, the clip the
  pointer is in takes the edge, and only its bracket shows.
- Fades follow the rule their own drags keep: together no longer than the clip (one may be
  longer than half of it). Stretching a clip refits the fades it had when the drag began, so
  a 3 s fade-in on a 4 s clip stays 3 s, and a clip shrunk and grown again in one drag gets
  its fades back. Trimming keeps the fades from overlapping. The assistant's set_clip
  stretches first and then fits the fades asked for.

### Fixed
- A Files preview (or playback) with under one sample left could play silence forever.
  Previews and playback now end there.
- A .sesx save waiting at the compatibility window could save the wrong thing. It now writes
  the audio planned when Save was chosen; an edit made meanwhile stays unsaved, and a source
  closed meanwhile fails the save with a message.
- A session save that failed could leave a source's own WAV overwritten (and without its
  bext/INFO metadata). Sources are written with their metadata to a staging file beside
  them, and moved into place only once the session file is written.
- Save All saves one file at a time and waits while a Replace question or an error message
  is up (several questions replaced each other, leaving files unsaved). Its status line says
  what the session's save did ("the session saved", "waits for the compatibility question").
- Opening the last session on start-up skipped a session saved as .xml. Open Recent no
  longer lists .xml files that are not sessions.

## 0.20.0 (2026-12-02)

### Changed
- File > Open Recent lists sessions only (.sesx, .acsession, a session .xml and the older
  .audiocraft projects). Audio files opened or saved, exports and mixdowns no longer go
  there, and ones an older version listed are left out.

### Fixed
- Dragging a clip's stretch handles in Multitrack could make its fades overlap. Each fade
  stays within half the clip, as with the AI assistant's stretch.
- A session that could not be saved (a clip whose source file is closed) said so only after
  Save As had asked where. It now says so first.
- Cancelling a .sesx save at the compatibility question, or a session file that could not be
  written, left the changed sources already written to new WAVs and the open files pointing
  at them. The sources are now written with the session file and adopted only once it is
  written. A failed save takes its new WAVs away again.
- A Files preview cut out input monitoring, and set the editor's level meters. Monitoring goes
  on under a preview, and the meters are left alone.
- A scrub that took over a Files preview played the preview's last block once more.
- Save All said "Saved N files" even when some saves failed or were cancelled. It now counts
  the files really written ("Saved 1 of 3 files; 2 not saved").

## 0.19.3 (2026-12-02)

### Fixed
- A file could look saved while its newest edit was not on disk: Gain, Save, Undo, then
  Reverse left the file clean (no Save prompt on close, the Reverse lost). A new edit, or a
  moved fade handle, after undoing past the save now marks the file unsaved.
- Playback crashed on an output device with more than 64 channels (MADI, Dante, a large
  interface). AudioCraft plays its 64 outputs and keeps the others silent.
- Saving a session with a clip whose source file was no longer open pointed that clip at the
  session's first file, so it played the wrong audio when reopened. The save is refused with
  a message naming the clip.
- A Files preview that ended exactly on an audio block's end lost its last block.
- An AI assistant stretching a clip (set_clip with stretch_percent) could make its fades
  overlap. Each fade stays within half the clip, as when it sets the fades.

### Tests
- A test for each fix. The video export window test waits the frame the window needs before it
  shows (it failed now and then).

## 0.19.2 (2026-12-02)

### Fixed
- AudioCraft could crash where a setting had to stay between two limits that had crossed:
  - Effects on a file with a low sample rate. Interpret Sample Rate allows 1000 Hz and New
    Audio File offers 6000 Hz. The De-Esser, Multiband Compressor (a high Low/Mid
    crossover), Guitar Suite, Center Channel Extractor and Scientific Filter then crashed.
    They now keep their frequencies below the file's Nyquist limit.
  - The spectral selection's gain knob, when the spectral lanes were short (the border
    between waveform and spectral display dragged down, a stereo file).
  - Dragging a Graphic Phase Shifter curve point between two neighbours very close together.
  - The drop line while dragging an effect in a very small Effects Rack.
- Preferences > Control Surface could crash showing an access token edited by hand with an
  accented letter in its first characters.

### Removed
- Code nothing used any more: an older copy of the Effects Rack panel, the old-style menu rows
  (every menu draws the craft rows now), and the effect category list only that panel read.

### Tests
- A plain `cargo test` failed five tests: it runs tests side by side, and they share the
  theme, the keymap and the preferences' limits. The project's cargo settings now run them
  one at a time (as `--test-threads=1` did), so every way of starting the tests passes.
- New tests: every effect at 1000, 4000, 6000 and 8000 Hz; the spectral gain knob in a short
  lane; the token preview with an accented letter; the never-panicking clamp.

## 0.19.1 (2026-12-02)

### Fixed
- Input that never went through 0.19.0's new rules is now stopped in one place. While the Save
  Changes question is up, being answered, or an action waits for it:
  - The menu bar and toolbar are disabled. Shortcuts, commands and the command palette are
    refused, so no dialog (Gain...) can open over the question.
  - Clicks behind the question no longer reach panels or tracks.
  - Inserts are refused, including Insert into > Existing Multitrack Session, so no clip
    lands in a session that is about to be replaced.
  - An AI assistant may look but not edit.
- Preferences and the command palette stayed open next to the question, so you could change
  preferences mid-question. They close when the question starts; Preferences as its Cancel
  does.
- Cancelling Generate Speech for the question left its preview playing. It stops.
- A running Batch Processor keeps its progress window: the batch finishes, and the question
  comes once that window is closed.
- "The files that came with it were opened" counted files it tried to open. It now counts
  files that really opened ("1 of the 2"), and shows them in the Waveform Editor.
- Out-of-date notes on the waiting action and the question's start.

## 0.19.0 (2026-12-02)

### Changed
The Save Changes question and the dialogs were patched over several rounds, and each patch
brought about as many new problems as it fixed. Two designs are replaced:

- **One thing on top at a time.**
  - The Save Changes question never draws or takes keys while any dialog is on screen. A
    dialog the question's own answer opens ("Could not save", a file-exists question) is on
    top until it is answered, and then the question comes back.
  - When the question starts, a dialog AudioCraft raised (a message, a finished export, the
    video colour question, a file-exists or Sample Rate Mismatch question) stays on top. A
    dialog you opened (Gain, an effect, Preferences) is cancelled, as its Cancel button
    would, so it can never act later on a file the answer closed.
- **One action waiting at a time.** Opening a session (with the files that came with it) or
  Insert into > New Multitrack Session waits for the Save Changes answer as the one waiting
  action. A second request while one waits is refused with a message, never queued behind it.
  When it runs, it checks what it works on: a file closed meanwhile, or a session file moved
  away, is said in a message.

### Fixed
- The question opened on top of a file-exists question during a save, and Enter answered the
  question (Save again) instead of confirming the replace. Sample Rate Mismatch questions too.
- Ctrl+Enter or Ctrl+Esc used by the question still reached the next dialog. Every Enter and
  Esc press of that frame is now used up, whatever modifier is held.
- A dialog you opened (Gain) could act on the wrong file after Don't Save had closed its own.
- The audio files that came with a session were lost if the session file had moved before you
  answered. They now open on their own, and a message says so.
- You could be asked Save Changes twice about the same session (an insert and an open
  waiting), or a session you asked to open was dropped with only a status-bar line.
- Two doc comments had merged onto the wrong function, and a comment in the close question was
  out of date.

## 0.18.8 (2026-12-01)

### Fixed
- Insert into > New Multitrack Session could throw the session away and insert nothing, if the
  file being inserted was closed while its Save Changes question was up. A waiting insert now
  checks that its file is still open, and otherwise keeps the session as it is. A waiting open
  checks that its session file is still there.
- An insert and an open waiting together could ask Save Changes about the Untitled Session
  the insert had just made. Only one runs; the other is named in the status bar.
- Closing the window while a dialog you opened (Gain, Preferences, the Batch Processor) was on
  screen seemed to do nothing, and the Save Changes question popped up later. Only dialogs
  that come on their own (a message, a finished export, the video colour question) hold the
  question back.
- A key the Save Changes question used (Enter, Esc) is used up, so no dialog drawn later in
  the same frame acts on it too. This was reported to close "Could not save" at once; the
  tests could not make that happen, but the key can no longer reach it.
- The video colour question replaced whatever was on screen (a Sample Rate Mismatch question
  lost its clip). It now waits in the queue like other dialogs.
- A dialog shown with nothing on screen could jump ahead of older ones still waiting (and show
  a message twice). It now takes its place at the end.
- Encoding declarations with more spacing (two spaces, a tab, a line break around the =) were
  misread, so a Shift_JIS session opened garbled. Any whitespace on both sides is skipped.

## 0.18.7 (2026-12-01)

### Changed
- One rule for what may appear on screen. A message, or a finished export's window, never
  replaces another dialog: it waits behind it, and the same message is never queued twice.
  The Save Changes question steps aside while a message is shown, so the message is read while
  it applies, and Enter dismisses the message without pressing Save again. A Sample Rate
  Mismatch question waits for any dialog, the Save Changes question (also while its answer is
  carried out) and the Relink Media window.

### Fixed
- Opening a file while the Save Changes question was up showed "answer the Save Changes question
  first" only after it was answered, or never when quitting. It shows at once.
- A finished video export could replace a Sample Rate Mismatch question, and that file was
  never added.
- A "Could not save" raised while the Save Changes answer was carried out appeared over the
  question; Enter then pressed Save again.
- A Sample Rate Mismatch question could open over the Relink Media window.
- Three double-clicks while a question was up gave three identical messages to click through.
- Insert into > New Multitrack Session replaced a session with unsaved changes without asking.
  It now asks Save Changes first, as everything else that replaces the session.
- Sessions declared US-ASCII were refused when they held a stray byte; they open again, as
  0.18.5 did. A space around the = in `encoding = "UTF-8"` got the session refused, naming a
  blank encoding; it is read as written.

## 0.18.6 (2026-12-01)

### Fixed
- The work queued for a session (clips still decoding, Sample Rate Mismatch questions waiting,
  and the one on screen) now goes in one place, at the moment that session is really replaced
  or closed: opening a session, New Session, Close Session.
  - A session that fails to open keeps the open session's queued work. Before, it was dropped
    before the new file was even read.
  - After New Session or Close Session, a leftover question no longer pops up in the next
    session and puts its clip there.
- Sessions in another declared encoding (Shift_JIS, KOI8-R, GBK...) opened with garbled file
  names and offline clips, and no word why. They are refused again with the reason. Only a
  file that says UTF-8 (or nothing) and holds a stray byte opens with that byte read as
  Windows-1252.
- An error message no longer replaces a question on screen. A file that fails to decode while
  a Sample Rate Mismatch question is up is said once that question is answered (0.18.5 said
  this was fixed; it was not). Any message waits like this, also behind the Save Changes prompt.
- A Sample Rate Mismatch question could open on top of the Save Changes prompt. It now waits
  for it.
- A file met twice in one open (a folder and a file from inside it) was added twice. It is
  added once.

### Corrected
- 0.18.5 said a Ctrl+W close, once answered, always closes the file. For a file the session
  uses, Close Session closes it together with the session, so if the session's question is
  cancelled the file stays open: the session still uses it. This is intended, and the
  0.18.5 note now says so.

### Tests
- The tests for these rounds assert their conditions instead of skipping their checks when a
  condition does not hold.

## 0.18.5 (2026-12-01)

### Fixed
- Opening a project folder (a session and its audio) added every audio file again on a new
  track, so clips played twice. Files the session already uses are left as they are; only the
  others come in.
- Only one Sample Rate Mismatch question was shown when several files with another sample
  rate came at once; the others were never added. The questions now come one after the other.
- Sessions with a stray Latin-1 byte in a file that says UTF-8 (or with no declaration) were
  refused with a wrong reason. They open again: valid UTF-8 is read as UTF-8 and each stray
  byte as Windows-1252.
- A Ctrl+W close that had been answered was undone by a Cancel on a later question. Once
  answered, the file closes at once. A file the session uses closes together with the
  session, so if the session's question is cancelled it stays open, still in use.
- An empty audio file that came with a session waited forever to be placed, and could later
  land on the wrong track.
- A file that failed to decode left an empty track behind. Its track is now chosen when the
  clip lands, so nothing is left for a file that never arrives.
- Clips still decoding for one session could land in the next session opened. Opening a
  session now drops them, and the questions waiting about them.
- The "Import a session" comment is back on its function.

## 0.18.4 (2026-12-01)

### Changed
- Every way of opening files hands all its files over in one go, to one place that decides the
  order and the editor. This covers File > Open, Open Recent, a drop on the main window or on
  an undocked window, a double-click from Explorer, and the files AudioCraft starts with. The
  checks are therefore the same everywhere. A session opens first, after the save question
  when needed, and audio that came with it goes into the new session, each file on a track of
  its own. A refused open changes nothing.

### Fixed
- Dropping a session together with audio files put the audio into the old session, which was
  about to be replaced, and the new session opened without it.
- Several sessions in one drop or hand-over loaded one after another (the last one won
  silently), or failed with a misleading error. Now the first opens and a message names the
  others (one session at a time).
- Open Recent switched to the Waveform Editor before the open was refused (while recording),
  and for sessions named `.SESX` or `.audiocraft`.
- A session in a non-UTF-8 encoding loaded with its file names garbled ("Lärm.wav" became
  "L?rm.wav"), and its clips showed as missing with no word why. Sessions declared ISO-8859-1
  or Windows-1252 now read correctly; any other non-UTF-8 text is refused, and the message
  says why.
- The encoding declaration is no longer rewritten, which could change text in the session.
  UTF-16 is read the way the XML reader itself reads it (one reading, `craft_xml::to_utf8`).
- A false "File in use" when pressing Ctrl+W on a file the session uses while Close Session was
  asking. The file closes after the session.
- A drop on an undocked window during a save question still imported audio.
- A folder named like a session ("Mix.sesx") could load the session inside it without the
  unsaved-changes check. A folder is treated as a folder.

## 0.18.3 (2026-12-01)

### Fixed
- A clip's tail lost its last held-back sample: with a 1-frame delay the tail never played and
  clicked at the start of the next playback. Every held-back sample now plays out.
- A delay that grew while playing (a send switched on, a plug-in adding latency) jumped back
  and played about 43 ms of the track again. It now leaves a short silence instead, and never
  plays audio twice.
- Ctrl+W during Close Unused or Close Session added the file to the question, but the file
  stayed open whatever the answer. It now closes once answered.
- Dropping a session on the window, or opening one from Open Recent, replaced an unsaved
  session without asking, even across a Close All question. Every way a session opens now asks
  first and waits for a question already up.
- "Already open" now ignores letter case and slashes (F:\Music\Song.sesx is f:/music/song.sesx).
- `.xml` sessions in UTF-16, or with a long header, are recognised and open.
- A doc comment that sat on the wrong function.

### Tests
- The delay lines now have sample-exact tests, written before the fix: a tail ending with a
  1-frame and an N-frame delay, a delay that grows or shrinks while playing, a send switched
  off and on, and a whole mix held back by a slow send bus. The mix is rendered in one go and
  in 97-frame blocks, and must equal the same mix without the delay to the last sample.

## 0.18.2 (2026-12-01)

### Fixed
- Opening a file while a Save Changes question was up cut across it. After Close All, the rest
  closed without asking; during quitting, the quit was silently dropped. Now nothing opens
  while a question is up, and a message says to answer it first. Close All, too, waits for a
  question already up.
- Ctrl+W during the session question replaced it, and the double-clicked session then
  replaced the unsaved one without asking. The file is now asked about after the session.
  The session question is never skipped: if it ends unanswered, it is asked again. Quitting
  during it joins the question, and nothing opens afterwards.
- Double-clicking the session that is already open reloaded it from disk over its unsaved
  edits. It now just comes forward ("already open").
- Delay lines that were not used (a send switched off, a track heard only through its send)
  kept old sound. It played as a burst when the send came back, and kept the track
  processing. They are emptied when not in use. Under automated Mute, the send carries
  silence on, so nothing is left behind.
- A latency change while playing cleared the delay line (a gap or click). The delay now only
  moves where it reads, keeping the sound.
- Any `.xml` (markers, presets) was taken for a session: the save question came up and then
  it failed to open. An `.xml` is a session only when it holds one.
- Opening several sessions at once opened only one, silently. The first opens and a message
  names the ones that were not opened (one session at a time).

## 0.18.1 (2026-12-01)

### Fixed
- A session double-clicked in Explorer replaced the open one without asking, and unsaved work
  was lost. It now goes through the Save Changes prompt first. Save or Don't Save opens it;
  Cancel keeps the open session. File > Open does the same. Nothing is opened while recording,
  exporting or saving: a message says so, to open it again afterwards.
- Sound held back for delay compensation stayed behind when a clip ended or the track was
  muted: the end of the clip was missing and came back as a glitch at the next clip or after
  unmuting. It now plays out after the clip. Muting empties it.
- Deleting or reordering tracks while playing could play leftover held-back sound from another
  track. Each track's delay belongs to that track (by its id).
- Switching a pre-rendered track's automation between Off and Read now renders it again, so the
  old automation no longer plays.
- A pre-fader send taken before a post-fader rack with latency reached the bus early by the
  rack's latency (flamming). It now waits for it.
- Inverted polarity was cancelled on pre-rendered tracks (inverted in the render, then again
  live). It is applied once.
- A double-clicked file could open in two AudioCraft windows when the running one answered
  slowly: a new start now waits longer for the answer than the running AudioCraft waits for
  the request.
- The `--demo` window no longer takes double-clicked files.
- A delay that changes while playing no longer allocates memory in the audio thread (room is
  made beforehand), which could cause dropouts.
- The Save Changes buttons are named for screen readers.

## 0.18.0 (2026-12-01)

### Changed
- Files opened from outside go to the AudioCraft that is already open. A double-click, "Open
  with" or a file dropped on the program used to start a whole second AudioCraft (window, audio
  device, plug-in list) every time, which was slow. Now the open AudioCraft opens the file at
  once and comes to the front. The new start closes straight away. It talks over this computer
  only, with a secret token. AudioCraft 0.10.0 and other copies older than 0.18.0 do not listen
  for this, so with one of those open a double-click still starts a second copy.

### Fixed
- Pre-fader sends got the rack's effect when the rack was post-fader (+12 dB Amplify sent 12 dB
  too hot), and the rack's plug-ins got a 4-channel buffer. The rack now gets the track's two
  channels only.
- A pre-rendered track with a post-fader rack that has latency (a look-ahead limiter) dropped
  out or clicked at the edge of the rendered stretch. The check uses the times actually read.
- Delay compensation now includes a send's bus chain. A track whose send goes through slower
  busses (Drum Group → Mix Bus) holds its own output back to match, instead of the send
  arriving late (flamming).
- Busses routed into each other in a loaded session (`.sesx` or `.acsession`) showed that
  routing but played to the Master. The first bus of the loop now goes to the Master when the
  session opens, so what is shown is what plays.
- set_routing's description now says a bus can go to a hardware output.
- A pre-render is no longer made again for things it does not hold: a send's level, the fader,
  a post-fader rack's knobs, the track's name and look.
- Outdated notes that said busses only feed the Master.

## 0.17.0 (2026-12-01)

### Added
- A bus can feed another bus (Drums → Drum Group → Mix Bus): choose it in the bus's output menu
  (Bus), through an assistant's set_routing, or open it from a `.sesx`. A route that would lead
  back into itself plays to the Master instead. Busses are mixed in order, and each bus on the
  way counts for the delay compensation.

### Fixed
- Soloing a bus keeps every track that feeds it playing, also through other busses (soloing the
  Mix Bus keeps the drums going into the Drum Group).
- A smooth delete shorter than its fade (a 1 ms click with a 10 ms fade) mixed the audio after
  the cut with a slightly shifted copy of itself, an audible comb filter. The fade is now never
  longer than what is deleted.
- A post-fader rack with a pre-fader send sounded different with Pre-render on (the bus got the
  effects' output) and off (the bus got the dry sound). A pre-render of such a track now holds
  only its clips; the rack runs live after the fader, as without it. The mix is the same either
  way.
- The pre-fader send's sound is kept in the track's own buffer, so nothing is allocated in the
  real-time audio path each block (that could cause dropouts).
- Automated Mute now silences a track's sends too: a vocal muted by automation no longer feeds
  the reverb bus.
- A cancelled or failed save no longer leaves its "doubled extension" note for the next save.

## 0.16.3 (2026-12-01)

### Fixed
- A punch-in recording, and Play with pre/post-roll, now stop at the end of the post-roll. A
  refreshed mix used to move the end out to the session's end.
- A pre-fader send no longer follows the fader when the track's effects rack is post-fader. It
  takes the track's sound from before the fader.
- Soloing a bus no longer silences the tracks that feed it. A track routed into the soloed bus
  keeps playing into it. A track that only sends to it is heard through the bus alone.
- A track set to "Out 3/4" on a device with only two outputs was silent in live playback. It now
  plays through the Master until those outputs exist.
- Changing the crossfade or overlap preferences (automatic crossfades, their curve, overlapped
  portions, smooth fade points) now renders pre-rendered tracks again, and refreshes the live
  mix at once.
- Dragging several picked clips from different groups now brings every group along, so no group
  is split.
- Smooth delete removed up to 200 ms more than the selection and shifted everything after it.
  It now removes exactly the selection; the deleted audio fades out under what follows.
- A plain Save writes the very file the session came from, never a cleaned-up name (a doubled
  extension such as "x.sesx.sesx" is still repaired, and the status bar says so). A session
  in the older `.audiocraft` format, which is only read, asks where to save.
- A bus with Pre-render on kept the pre-render gauge on "busy" forever (busses are never
  pre-rendered). It is left out now.
- (Saving as `.sesx` losing busses and their routing was fixed in 0.14.0.)

## 0.16.2 (2026-12-01)

### Fixed
- Double-clicking a session did nothing, or started the installer. Windows had kept the
  "Open with" choice of an older AudioCraft (in a folder that no longer exists) for
  `.acsession`, and of the 0.10.0 installer for `.sesx`. Now:
  - Each time it starts, AudioCraft points Windows' open command for it at itself, wherever it
    now lives. It also offers itself for sessions (and audio files) under "Open with", and
    becomes the default for `.acsession` when no other program claimed it.
  - An "Open with" choice of an AudioCraft installer opens the file in AudioCraft.
  - The installer, started with a file, opens it in the installed AudioCraft instead of
    installing again (or installs, then opens it).
  - Only your own settings are written, and only values that differ. The program you picked
    for a file type (Open with > Always) is never changed.
- Relink Media now says when it is done. Once every missing file is found and linked, a green
  notice says the session is complete, with a Done button that closes the window. Each linked
  row shows "Linked" in green, and the status bar says "All media found". After a search it tells you
  to press Relink.

## 0.16.1 (2026-12-01)

### Fixed
- Export Video with Mix could leave no video behind with nothing to say why:
  - A name typed without an extension (as the save window allows) gave the decoder no file type,
    so it could not write anything. The video's own extension (".mp4", ".mov"…) is now added.
  - The export ran out of sight, with only a line in the status bar. A progress window with
    Cancel now shows while it is written; a cut that is encoded again can take a while.
  - When it is done, a window says what the video was saved as and in which folder, with
    "Show in Folder".
  - An export that writes an empty file now counts as failed, and Cancel removes the
    half-written file.

## 0.16.0 (2026-12-01)

### Added
- File > Export > Video with Mix opens a window that sets what goes into the video:
  - The sound's From and To: it starts on the selection when there is one, or the whole sound.
    "Use Selection" and "Whole Sound" set it again.
  - The picture's From and To: by default the picture follows the sound (the same times, kept
    within the video). Untick "Picture follows the sound" to give it a range of its own;
    "Whole Video" takes all of it.
  - The window says how long the video will be. It also warns when the sound is shorter (the
    end is silent) or longer (its end is cut) than the picture.
  - The times can be typed, or dragged sideways to scrub them, as the other time readouts.
- A picture that starts after the video's beginning is encoded again (H.264; VP9 in WebM), so
  it starts on the exact frame. One that starts at the beginning is still copied as it is.

### Fixed
- A WebM video export wrote AAC sound, which WebM cannot hold. It now writes Opus.
- Time fields in a form window registered their drag twice a frame (an egui "ID clash").

## 0.15.0 (2026-12-01)

### Added
- AI assistants (MCP) can draw curves and set handles, as you do with the mouse:
  - `set_automation` takes keyframes with a curve: "linear", "hold" (stays, then jumps),
    "bezier" (smooth, its handles in line) or "broken" (handles that move on their own), and
    the Bezier handles themselves (`in` and `out`, as seconds and value from the keyframe).
    Without handles a Bezier keyframe gets ones that follow its neighbours, and on a smooth one,
    one handle given mirrors the other. A `curve` beside the keyframes curves them all.
  - `set_curve` changes one keyframe's curve and handles without redrawing the envelope.
  - `get_automation` shows each keyframe's curve and handles.
  - A clip's fades: `set_clip` sets the fade-in and fade-out shapes (-1 to 1, as dragging the
    fade's handle), and `set_automation` with `fade_in` or `fade_out` shapes a fade point by
    point, curves and handles included.
  - On/off envelopes (mute, rack power) always hold, whatever curve is asked.

## 0.14.0 (2026-12-01)

### Added
- AI assistants (MCP) can now do everything to a mix that you can:
  - `add_bus` adds a bus track, and `set_routing` sets a track's output (the Master, a bus, a
    hardware output or none) and its send (which bus, level, pre/post fader, on or off).
    `list_tracks` shows each track's routing, what is automated, and each clip's stretch.
  - `remove_track` deletes a track. When it is a bus, the tracks that went into it go to the
    Master and sends to it switch off.
  - `move_effect` reorders a rack. A track's effect automation moves with its effect, and
    `remove_effect` takes the effect's automation away with it.
  - `get_automation` and `set_automation` read and draw envelopes: a track's volume, pan, mute,
    rack input/output/mix/power, Track EQ and every effect knob, the Master's volume, and a
    clip's volume and pan. The lane opens in the timeline, and a track whose automation is Off
    is set to Read so the envelope plays.
  - `set_clip` stretches a clip (`stretch_percent`), as the stretch handle does.
  - Each change is one undo step named "Assistant: …".

### Fixed
- A `.sesx` save lost the mix's routing and automation. It now keeps bus tracks, each track's
  output (a bus, the Master, a hardware output or none), its send (bus, level, pre/post fader,
  on or off), polarity, recording input, and the volume and pan automation of the tracks and the
  Master. Opening the file again brings all of it back.

## 0.13.0 (2026-12-01)

### Added
- AI assistants (MCP) can turn effects' knobs and sliders.
  - `get_effects` shows a rack's effects with every knob: label, value, range, and options for a
    choice. The rack can be a track's, the Master's, the open file's or a clip's.
  - `set_effect` turns a knob by its name (any letter case), kept within its range. It also
    switches an effect on or off and sets its mix. Each change is heard at once and is one
    undo step.
  - `remove_effect` takes an effect off.
  - `add_effect` and `list_effects` now also take built-in plug-ins by id, for a plug-in that
    shares a name with one of AudioCraft's own effects.
- Copy and paste effects. Pick several in the Effects Rack (Ctrl+click adds one, Shift+click a
  run), then Ctrl+C. Pick a slot in another track's, clip's, the Master's or the file's rack and
  press Ctrl+V: the copies go in at that slot, with all their settings, and the effects already
  there move down; none is replaced. Ctrl+X cuts and Delete removes every picked effect. The
  slot menu also has Copy, Cut and Paste Effects Here.
- Alt+drag a track by its colour strip to copy it to where it is dropped, with its clips and
  effects (one undo step).
- The track headers' width can be changed by dragging the edge between the headers and the clips,
  and double-clicking that edge resets it. The width is kept with the preferences.

## 0.12.0 (2026-11-30)

### Added
- Several tracks can be picked by their headers and deleted together. Click a header to pick
  one, Ctrl+click adds or takes one away, and Shift+click picks a run. Delete or Backspace
  removes the picked tracks in one undoable step. A click among the clips lets them go.

### Changed
- Resizing the tracks with the wheel over their headers (or Alt+wheel) keeps the spot under the
  mouse in place, as zooming does.
- "Allow all until AudioCraft closes" in an assistant's request window now also lets through the
  requests already waiting, instead of asking about each of them again.

### Fixed
- egui's red-and-white developer warnings ("ID clash", "request_discard … frames in a row") no
  longer show in the everyday build, as in a release build. The tests still build egui with
  them on, and look for them in the assistant's request window, in Preferences > Control
  Surface (with an assistant's activity) and while an assistant edits.

## 0.11.1 (2026-11-30)

### Fixed
- Changing the track heights while scrolled down kept the scroll position, but the rows above
  the view grew or shrank too, so everything moved away. Now the track at the top of the view
  stays there, at the same place in it. This covers the wheel over the track headers and the
  vertical navigator's wheel and grips, and it allows for clamped and minimized tracks, which do
  not scale.

## 0.11.0 (2026-11-30)

### Added
- AI assistants (MCP) can work in the project beside you, live:
  - `get_changes` lists every change, numbered, with whose it was ("you" or "assistant"), so an
    assistant sees what you did since it last looked.
  - New tools to build in a session: add_track, add_clip, move_clip, set_clip (gain, mute, fades,
    name), remove_clip, add_marker, add_effect (also on the Master), list_effects. list_tracks
    now shows each clip's index, gain, mute and fades, and each track's effects.
  - An assistant's edits appear at once, named "Assistant: …" in History and the status bar,
    with "AI working" shown while it is active. Ctrl+Z takes them back.
  - An edit that arrives while you drag something waits until you let go (at most 5 s), so you
    and the assistant never pull at the same clip.

## 0.10.0 (2026-11-30)

### Added
- Installers:
  - Windows: `AudioCraft-0.10.0-setup.exe` installs for your user (no administrator), with a
    Start menu entry and a desktop shortcut, and can be uninstalled from Settings > Apps
    (`installer/`, `scripts/build-windows-installer.py`).
  - Linux: `AudioCraft-0.10.0-x86_64.AppImage` (`scripts/build-appimage.sh`, with the official
    AppImage tools kept in `tools/appimage/`).
- `audiocraft --bench OUT` times every effect and the offline work, and
  `scripts/compare-bench.py` compares two runs. `docs/PERFORMANCE-WINDOWS-LINUX.md` shows Windows
  and Linux (Fedora 44) on the same computer: now even overall.
- On Linux, a missing window library is named with its install command, instead of a crash.

### Changed
- Stretch and pitch shift give each processor core a bigger share: 30–60 % faster (stretch to
  200 %: 93 → 66 ms on Windows, 184 → 73 ms on Linux).

### Tested on Linux
- In Fedora 44 (WSLg), the AppImage opens the Waveform, Multitrack and Mixer views, drawn as on
  Windows and as fast: about 2.4 s to open, draw and save a screenshot on both.
- The full test suite runs natively on Linux. Two tests assumed Windows: a `C:\` path, and the
  first control named "Markers", whose order follows widget ids that differ between systems.
  Both now work on either system: all tests pass on Linux (373; one more test exists only on
  Windows), as on Windows (374).

### Fixed
- Linux builds had no icon or desktop file beside the program: newer Cargo (as on Fedora) lays
  out its build folders one level deeper, and `build.rs` now finds the release folder by name.

## 0.9.0 (2026-11-29)

The first numbered version. It holds everything up to now. These are the latest changes.

### Added
- Version numbering: `audiocraft --version`; the About box shows the real version (it said 1.0).
- Save from the File menu writes a long recording (over a minute) in the background, with a
  progress window, so the window never freezes on it.
- Export, Mixdown to File and Mixdown to New File:
  - They run in the background, with a progress window and Cancel.
  - Each track renders on its own processor core.
- Preferences > Effects:
  - "Use several processor cores" and "Most cores to use".
  - Drawing through the graphics card's own interface (wgpu).
- Stretch and Pitch:
  - The playhead moves with the preview, and a click or scrub seeks.
  - The preview renders ahead and behind in 20 s pieces, so going back plays at once.
  - New Duration can be typed.
  - Interpret Sample Rate's new duration and pitch can be typed.
- `docs/EFFECTS_PERFORMANCE.md`: every built-in effect's speed.

### Changed
- Effects that are many times faster:
  - Convolution Reverb (the Cathedral room) and the FFT Filter.
  - The noise and reverb cleaners.
  - Pitch Correction, Phase Correction, the Graphic Phase Shifter and the Click Remover.
- Stretch and Pitch: a smoother stretch (a phase vocoder) that is 3–6× faster. The effect is
  heard during any playback, with no Preview buttons.
- The playback time and the Selection/View times keep a steady width.

### Fixed
- `audiocraft --help | head` (or `--inspect-session`, `--batch` into a closed pipe) crashed on
  Linux. It now stops quietly.
- Sliders that let go mid-drag, and the red "request_discard" warning while dragging.
- Space started the focused button instead of playback.

### Build
- Built and run natively on Fedora 44 with Fedora's own Rust (1.100). The cross-build from
  Windows works too.
- The folder holds everything its build reads: craft-libs is vendored in `vendor/craft-libs`, and
  the build runs offline.
- `scripts/check-build-files.py` checks that nothing is read from outside the folder, and
  `scripts/check-case.py` checks letter case in file names for Linux.
- `scripts/build-linux.sh`:
  - Checks the Rust version and the folder before building.
  - Installs only what the build needs.
  - Builds offline.
  - Works on a minimal Fedora.
- The packer's list (`build-files.txt`) now includes `packaging/`, which the Linux build uses, and
  this changelog. It also leaves out every build-output folder.
- No compiler warnings left.
