# Working on AudioCraft (agents and humans)

- **Clean room:** use only public documentation and shortcut lists of other audio editors. Never inspect,
  decompile or copy another product's files, code or artwork.
- **Never crash:** return `Result`/errors instead of panicking. Avoid `unwrap()` on user data, and avoid
  `clamp` with bounds that can cross. Every crash fix ships with a regression test.
- **Commands:** every feature is a command in `src/commands.rs` with an ID, title, shortcut and doc,
  runnable through `App::exec`. Wire it to a menu or shortcut, then regenerate `docs/COMMANDS.md`
  from `audiocraft --list-commands`.
- **Licensing:** any added asset needs a clear licence and an attribution in `README.md` in the same change.
- **Running tests:** only `cargo test --target-dir ../AudioCraft-build/alt -- --test-threads=1`, and kill any run
  that passes 120 s. Tests never scan or load real plug-ins: hosting is off under `cfg(test)` and
  the hosts search an empty temporary folder. A test that needs a real plug-in gets `#[ignore]`.
  The licence check (item168) runs the generator's check through Python: the full check needs
  Python, and without one that runs the test is skipped with a message, never failed.
- **Plug-in hosting:** `AUDIOCRAFT_NO_PLUGIN_SCAN=1` turns CLAP/VST3 hosting off;
  `AUDIOCRAFT_PLUGIN_PATH` (a PATH-style list) replaces the standard plug-in folders. On exit the
  app stops audio, drops every instance (each terminates its component/controller), runs the VST3
  module exits (`ExitDll`) on the main thread, and never unloads a plug-in DLL.
- **Paths and Open Recent:** follow the rules in `docs/PATHS-AND-RECENT.md` (text compare for
  lists, disk identity for anything that writes, deletes or plays; which open failures remove a
  recent entry). A change there starts with the rule and its test in `src/tests_rules.rs`.
- **Definition of done:** registered command, tests (including undo/redo where it edits audio), menu
  or shortcut, checked by screenshot (`audiocraft --screenshot out.png [--demo] [--multitrack|--mixer]`),
  `cargo build` and `cargo test` passing, docs updated.
- **Version:** `version` in `Cargo.toml` is the only version number (`MAJOR.MINOR.PATCH`; 1.0.0 was
  declared on 2026-12-23). A round that adds or changes features raises MINOR; a round of fixes
  raises PATCH; a change that breaks saved projects, settings or the command IDs raises MAJOR.
  Add an entry to `CHANGELOG.md` in the same change.
- **Packaging:** a new folder or file the build, the tests or the scripts read goes into
  `build-files.txt`. `python scripts/check-build-files.py` must print OK.
