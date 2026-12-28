# Saved values in the Play tab
<!-- dangle: depends=210 -->

Read first: `AGENTS.md`, `docs/design/game-code.md` (`save`, "What stays"), `docs/design/command-line.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`. Names below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A game keeps what its player has reached: `save.set("progress", { level: 3 })`, and after starting again `save.get("progress")` has it. It works in the Play tab, in `strobe play` and in `strobe test`. Browsers and programs, which do not run code yet, come with `later/548`.

Files: `crates/strobe-game/src/world.rs` (`Files`), `src/quick.rs`, `js/strobe.js`, new `tests/saves.rs`; `crates/strobe-core/src/live.rs`; `ext/strobe-native/src/game.rs`, `src/play.tsx`, `Play.test.tsx`; `crates/strobe-cli/src/tools.rs`; the template's `game-code` skill.

## In game code

```ts
import { save } from "strobe";

save.set("progress", { level: 3 });        // true, or false when it could not be kept
save.get("progress", { level: 1 });        // the second is given when there is none; without it: null
save.remove("progress");
save.names();                              // ["progress"], sorted
```

- Any JSON up to 1 MB for each name, 5 MB together. More is an error that says how much it was.
- Functions, clips and `NaN` are errors that name the place: "progress.hero is a clip. Save what you need of it, such as its x and y."
- `get` gives a copy; changing it saves nothing.
- `set` gives `false` when it could not be kept (full disk), with one line in the console. The game goes on.
- A value that cannot be read counts as not there, with one line in the console.

## Where it is kept

Two functions more in `Files`, with answers that keep nothing unless somebody says otherwise. They are the only way out; 548 and 980 use them too.

```rust
/// Keeps a text under a name, or forgets it. Err says why it could not be kept.
fn keep(&mut self, name: &str, text: Option<&str>) -> Result<(), String>;
fn kept(&mut self, name: &str) -> Option<String>;
fn kept_names(&mut self) -> Vec<String>;
```

- **Play tab:** `.strobe/play/saves/` in the project, with `play/` in `.strobe/.gitignore`. One file for each name: letters, digits and dashes as they are, everything else as `%XX`, and `.json` behind it. Written beside and renamed. The one before stays as `.old` and is read when the newest is broken.
- **`strobe play` and `strobe test`:** memory, empty at every start, so each run is the same. They never read or write the folder.
- Strobe's watching of files, `strobe check` and the file tree leave the folder alone.

## Forgetting

- The dots menu in the Play tab's row gets **Forget saved values**. It is grey when there are none. A game that is running goes on and finds nothing the next time it asks.
- `strobe saves` lists names, sizes and dates of what the Play tab has kept; `strobe saves --forget [name]` takes one or all away. One entry in `TOOLS`, so over MCP too. 980 adds to this command.

## Tests

- `saves.rs`: set, get, remove, names; a copy; too large, alone and together; a clip, a function and `NaN` inside, with their place; `set` that fails gives false.
- Folder: still there after opening the game anew; a broken newest file; names with `/`, `..` and umlauts stay in the folder; two names that differ only in capital letters do not meet.
- `strobe play` twice in a project that has saved values: both runs are the same, and the folder is as before.
- `Play.test.tsx`: saved, stopped, started: still there; forgotten. A screenshot of the menu. Look at it.
- `strobe saves`, `--forget` with a name, without, and with an unknown name.

## The guide

In `game-code`: keep progress in ten lines, read it with a check of what is in it, since an older version of the game may have written it.

## Left out

Browsers, programs, formulas, named values, types (548); slots, versions and pictures of saved games (980); saved values in play scripts (567).

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick --test saves`.
- Every test above exists and passes, and you have looked at the picture.
- Say plainly what you did not test. Do nothing from "Left out".
