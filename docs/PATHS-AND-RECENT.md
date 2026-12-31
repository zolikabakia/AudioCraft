# Paths and Open Recent: the rules

Six review rounds found bugs in these two areas that came from the previous round's fixes.
This page sets the rules once. Each rule is one function in `src/library.rs`. Each rule has
unit tests with temporary files in `src/tests_rules.rs`, one test per case found so far. A
change to these areas starts here: the rule, then its test, then the code.

## Paths

Two different questions get two different answers.

### P1. "Is this entry already in the list?": `library::same_path` (text only)

For lists: Open Recent's duplicates, recent.json on loading, background-check answers.

- The paths are compared as text, never on disk. A path on an offline share answers at
  once.
- Before comparing, both paths are normalized:
  - a Windows verbatim prefix is read as the plain path (`\\?\C:\x` is `C:\x`, and
    `\\?\UNC\srv\share` is `\\srv\share`);
  - `.` is dropped, and `..` takes back the part before it (never past the root);
  - on Windows `/` and `\` are the same;
  - letter case is folded on Windows and macOS.
- The answer is used only to keep a list tidy. It never decides what to write over, delete,
  or play.

### P2. "Are these the same file?": `library::same_file` (identity)

For everything that acts on a file: finding the open file for a path (`App::file_at`, so a
clip never plays another file's audio), whether a session save may write over a file, whether
the open session is the one asked for.

1. Spelled the same, byte for byte: the same file. No disk.
2. Different even after P1's normalization and case folding: different files. No disk.
3. Otherwise the spellings differ only by case, `.`/`..`, a verbatim prefix or slashes, and the
   disk decides. That is only ever the two paths of the question, so it is quick.
   1. Both canonical paths found: same when they are equal. On a case-sensitive folder,
      `kick.WAV` and `kick.wav` are two files, and `..` through a junction is wherever the
      junction leads.
   2. Canonicalizing fails (RAM disks, `subst` drives, some network file systems): the files'
      real identity decides (`library::file_id`: on Windows the volume serial number and the
      128-bit file id, which ReFS needs, falling back to the 64-bit file index; on Unix the
      device and inode). Same when both are found and equal.
   3. Anything else counts as **different**: one or both can't be looked up, or no identity is
      available. Size and times never decide, because copies made with `cp -p` match on
      them. Text never decides either.

A wrong "different" costs little: a second load of a file, or a free name such as "Song
(2).wav". A wrong "same" plays the wrong audio, or writes over or deletes another file. So
when P2 can't tell, the answer is different.

Never use text alone to decide what to overwrite or delete. Never use the disk to tidy a
list.

**Write guards** (`App::open_file_at_write`: may Save As, an export or a bounce write over a
file that is open in AudioCraft?) use P2 and then one more step, because a mapped drive and its
network path, a link, a `subst` drive or an 8.3 name spell one file differently and P2 calls
them different:

1. P2 says same: it is that open file.
2. Otherwise the target's disk identity (`library::file_id`) is looked up once and compared:
   1. with the identity each open file keeps. An import's worker looks it up, never the
      interface thread when a file opens; a save or relink takes it again. Equal: it is that
      open file. A lookup that fails on the import's worker (a slow share, a locked file) is
      not kept: the file counts as never looked up.
   2. then the open files on the target's own volume are asked again. That volume has just
      answered, so this is quick, and a file another program replaced since it was opened
      (a new file id) is still found. A file never looked up is looked up once.
   Files on other volumes are never asked, and neither is a file whose lookup failed before,
   so one file on a share that went offline never holds up a save.
3. The target can't be looked up (it doesn't exist yet): no open file is there.

The video export's own check (`video::export_reads_its_target`: is the target, or its
half-written file, the video being read?) is a write guard too: P2, then the disk identity of
each against the source video's.

Saving a file to its own path is never refused. When the same disk file is open a second time
under another spelling, that entry no longer matches the disk: it is marked changed and the
person is told.

### P3. Media paths saved in a session

- `relativePath` is written only when a real relative path reaches the media (`..` steps are
  fine; a `\?\` prefix is read as the plain path). Media in the session's own folder is
  written `./rain.wav`, so a new save is never taken for an older save's stand-in, even when
  the project is copied to another drive. Media on another drive gets an empty
  `relativePath`, never a bare file name standing in.
- On loading (`library::resolve`), the relative path comes first, because a library copied
  or moved as a whole should find its own copies, and so should Audition files that save bare
  names. Only a bare name where **no** relative path could reach the saved absolute path
  (another drive, another share) is a stand-in from an older save. It comes after the
  absolute path, so an unrelated `kick.wav` beside the session never wins over
  `D:\samples\kick.wav`. (A project saved by AudioCraft 0.21.8 or older and copied to another
  drive is the one case this order can't tell; saving it once writes `./` names.)
- Relink Media starts at the library root, unless that is only a drive or share root
  (`library::relink_start`). Then it starts in the session's folder, or else the first media
  folder that is no bare root, offline files' folders first. A search never starts at a bare
  root with the folders inside it searched too: when nothing but roots is there (a session
  saved at `E:\` with its media at `D:\`), it searches that root's own files only. A folder on
  another server than the session's own (`library::foreign_share`) is never a start: Browse
  and Search would connect to a server only the session file names.
- A Relink search's results carry the file each is for, so a result never lands on another
  file's row, even when the rows are rebuilt meanwhile ("List all session files" is also
  locked during a search). A search whose worker dies ends with a message, and one that
  stops at its entry limit says so instead of "none found". A second search leaves the
  rows already relinked alone.

### P5. Relinking a file goes through the import queue

- Relink never replaces a file entry directly, and never decodes on the main thread.
  `App::relink_file` asks for the audio through the import queue (`ImportQueue::start_relink`,
  with the length check on the worker). `App::finish_relink` swaps it into the same entry
  when it arrives. The file keeps its id, so every clip follows, and keeps its effects rack
  and markers.
- Relinked to a file that is open already, every open session's clips, undo steps and files on
  their way into it take that file, also those of the sessions put aside, and the length asked for
  is what all of them need (ISSUES #353, #960, #971).
- An arriving result is used only if it is the path asked for **last**, for the session
  **still open**. An older import or relink for that file is dropped, and so is a normal
  import for a file that has since been pointed at another path.
- An offline file dropped on the session or inserted again is read again: it may be back. If it
  is not, it is left out and the status bar says so (`App::file_to_place`, ISSUES #960).
- Only an **offline** file, or one with **no unsaved changes**, can be relinked; an edited
  file is refused with a message, so no work is lost.
- The window belongs to the session it was opened for: opening or making another session
  closes it and drops its waiting relinks. Its counts ("N still offline", "All media found")
  count only that session's files.
- Opening a session reports a placeholder still offline from an earlier session as missing
  too. A file that is there but can't be read says so, with the reason, instead of "could
  not be found".

### P4. Session file names a save repairs

When a save writes another name than the one the person (or the system dialog) confirmed (a
doubled `.sesx.sesx` repaired, `.sesx` or `xyz.` cleaned), that name never lands on another
file: a different file there gets a free name ("Song (2).sesx"), and the status bar says so.
The session's own file may be written over (P2).

## Open Recent

### R1. What goes in

Sessions only, by name: `.sesx`, `.acsession`, `.audiocraft`, `.xml`
(`app::has_session_ext`). Adding a session just saved or opened, and loading recent.json,
read nothing from disk. recent.json is de-duplicated on loading (P1).

### R2. What comes out: `library::unopened_from`, `Unopened::leaves_recent`

Earlier versions guessed whether a session that failed to open was gone for good: deleted,
versus on an unplugged drive or an offline share. They looked at the folders above it, at
mount points, and at where drives are mounted, on background threads. Each review found
another platform case where the guess was wrong. AudioCraft no longer guesses.

- An entry leaves the list **by itself** only when the load **read the file and it is no
  session** (it did not parse as one, or is not valid text): **NotSession**. The decision
  comes from the load's own error, and the file is never opened again to decide.
- **Any other failure keeps the entry** (**NotOpened**): not found, a folder or drive not
  there, a locked file, access denied, a network error. The message that says it couldn't be
  opened has a **Remove from List** button.
- **Open Recent > Clear Missing** lists the entries whose files are **confirmed missing**
  (`library::confirmed_missing`): the file's own folder answers that it is there, **holds
  something**, and the file isn't in it. A drive letter not there, an offline share, or an
  unmounted volume leaves the folder unanswered or empty (an fstab mount point such as
  `/mnt/usb` stays behind empty), so its entries are not listed.
  - The person confirms the list (**Remove N**). Each listed file is then looked at again,
    since the first answer may be minutes old, and only those still missing go.
  - Both looks run on a worker, **one at a time**: a click while a worker is still stuck on a
    network says so, and starts none.
  - **Every real change** to the list raises its change count: an entry added or moved to
    the top, Remove from List, Clear Recent, an automatic removal. Saving or opening the
    session already at the top changes nothing. A check whose list changed meanwhile says so
    ("Open Recent changed meanwhile"): it is never dropped silently, and no answer about an
    older list is offered or applied.
  - A worker that dies still lets go of its "busy" mark, so Clear Missing never stays
    locked.
- The person can always clear the whole list.

The cost is that a deleted session stays listed until it is taken out with one click (on
its message, or with Clear Missing).

### R3. Opening an entry

Opening an entry does not look at the disk first. `App::open_recent` hands the entry
straight to the session loader. A failed load says what went wrong, then applies R2. A
deleted `.xml` is never imported as audio.

Nothing is looked at on disk before loading. That includes the "is it the open session
already?" check, which compares text (P1): an offline share would freeze the window
otherwise. A wrong "same" there only means the open session stays open.

The same goes for a session that waits for a Save Changes answer: when the answer comes,
the load is tried, and nothing is checked on disk before it.
