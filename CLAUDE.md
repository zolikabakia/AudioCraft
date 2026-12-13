# AudioCraft: instructions for Claude

The project rules are in AGENTS.md: @AGENTS.md

## Say what is happening and why (briefly)

- Before each step, one line: what you are doing and why.
- When waiting (a build, tests, a check), say what is running and roughly how long it takes.
- End each turn with at most 10 lines: what changed, how it was verified, what is next or blocked.
- The builder conversation is cleared now and then to keep jobs starting fast. Keep the state in
  files (`ISSUES(N).md`, `FIXED.md`, `REVIEW.md`, the handoff), not in the chat: read them first each turn.

## Git

- Commit every finished change and push it to `main` straight away, so GitHub always matches this
  folder (the person's decision, 2026-12-13). No branches or pull requests.
- Commit only when the build and tests pass. Never commit secrets, `craft.json.bak`, `attachments/`
  or `questions.json`.

## Goal: completely onto CraftLibs

- Work through "Task list: completely onto craft-libs" in `docs/CRAFT-LIBS.md`, top down, when
  no other task is given. First: replace the bundled FFmpeg with `craft-media` + `craft-audio`.
  Why: one library for everything, a smaller download, no outside program to ship.

## CraftLibs progress

- End each job's summary with one CraftLibs line: the pinned commit, what moved onto it this job,
  and what is left (from `docs/CRAFT-LIBS.md`). Keep that file and the README's craft-libs
  section current. Why: the person follows the move onto CraftLibs.

## Screenshots on GitHub

- `README.md` shows the main views (Waveform editor, Multitrack editor, Mixer) in `docs/images/`,
  each both empty (no file or session loaded) and with one loaded (`--demo`). Take them from
  AudioCraft itself (`audiocraft --screenshot out.png [--demo] [--multitrack|--mixer]`) and retake
  them when what they show changes. Why: GitHub visitors judge the project by them.

## Keep the project folder small (clear up what is no longer needed)

Why: Craft Anything reads the project folder before every job. With ~50 GB of extra build output
in it (`target-alt`, `target-linux`), "Getting the builder ready" took 7-14 minutes.

- Only `target/` may hold build output inside this folder. Every other build goes to
  `../AudioCraft-build/` (tests: `--target-dir ../AudioCraft-build/alt`; Linux: `../AudioCraft-build/linux`).
  Never create another `target-*` folder here.
- Scratch scripts, test outputs, logs and screenshots go in `target/` or the system temp folder, and
  are deleted at the end of the turn once nothing needs them.
- When `target/` passes 30 GB, run `cargo clean` at the end of a turn and say so (the next build is a full one).
