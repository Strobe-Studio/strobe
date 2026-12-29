# Song page: Plays as and instrument download
<!-- dangle: depends=974 -->

This is part 3 of the old plan 360. Engine is 360; base page is 974. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/sound-and-tables.md` ("Music"), `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-sound/src/bank.rs` (350/966), `src/music.tsx`, `bin/instruments`, `crates/strobe-cli/src/tools.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Let a person choose recorded instruments on the song page, hear them before keeping them, and get them with one button if they are not installed.

## Files

- `src/music.tsx`
- new `crates/strobe-core/src/instruments.rs` — the download function, behind the same place and hash that `bin/instruments` uses
- `bin/instruments` — share or agree with `instruments.rs` (a test checks the URL, hash and path match)
- `Music.test.tsx` — extend
- tests in `crates/strobe-core` for the download helper

## The Plays as menu

- "Simple waves" (Square wave, Pulse, Triangle, Saw, Sine, Noise), then the real instruments **by group**, each group a part that opens; then "A SoundFont from this project".
- Choosing one plays three notes with it (for drums: four). The menu stays open so several can be tried; Enter keeps, Escape goes back.
- When the instruments are not installed the groups are grey, with the line: "The recorded instruments are not installed. Run bin/instruments." and the button **Get them**.
- **Get them** runs the same download in the background with "4 of 14 MB", checks the hash, and then goes on without a restart.
- Put the download in `crates/strobe-core/src/instruments.rs`:
  ```rust
  pub fn ensure_instruments(progress: &mut dyn FnMut(u64, u64)) -> Result<PathBuf, String>; // bytes done, total
  ```
  `bin/instruments`'s place and hash must agree with it (a test checks URL, sha256, destination); use the HTTP client the workspace has, or `curl` through the system if there is none. URL, sha256 and destination are the ones in 350.

## In a game

Show on the track panel: "Adds nothing: waves only." or "Adds 3.8 MB for Piano." (using `needed`/sizes from 967).

## Tests

Extend `Music.test.tsx`:

- With `STROBE_INSTRUMENTS=/nowhere`: the real instrument groups are grey, the missing line and **Get them** button are shown; simple waves still work.
- With the real instruments installed (skip with a printed line when not): groups open; choosing one plays three notes (four for drums); Enter keeps the choice and it is written to the file/ beside file; Escape reverts it.
- In-game size line shows "Adds nothing: waves only." for a waves track and a size for a real instrument track.
- The download helper's URL, hash and destination match `bin/instruments` (test reads both); a bad hash is refused with a clear message; progress reports bytes so "4 of 14 MB" can be shown.
- Do not require a live network in tests. Say in the report that a real download was not tested if you did not run it.

Run with `bin/hidden nsh test --target linux Music.test.tsx`.

## Left out

Changing notes and parts (362, 976), page audio for sound layers (305, 977), browser instruments (355).

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Music.test.tsx` and `cargo test -q -p strobe-core instruments`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
