# Play: the running game in a tab
<!-- dangle: depends=500 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/window.md`, `.agents/skills/nsh-window/SKILL.md`, `ext/strobe-native/src/stage.rs` and plan 500.

## Goal

**Play the game** opens a tab in which the scene runs as a game: every clip by its own clock, through `strobe_game::World` (500). No code, no input yet: a clip that moves is enough. From here on there is something to look at after every plan. 550 adds code, input and errors to this same tab, so build it the way it is to stay.

Files: new `crates/strobe-core/src/live.rs`, `lib.rs`, `Cargo.toml` (`strobe-game`); `ext/strobe-native/Cargo.toml`, `Cargo.lock`, `src/lib.rs`, new `src/game.rs`; new `src/game.ts`, new `src/play.tsx`; `src/tabs.ts`, `src/pages.tsx`, `src/commands.ts`, `src/top.tsx` (a few lines each); `docs/design/window.md`; new `Play.test.tsx`.

## Two kinds of playing

- **Space** and the **Play** button stay as they are: they run the timeline on the stage, for looking at an animation.
- **Ctrl+Enter** (Cmd on a Mac), **Play the game** in the View menu, and a small arrow beside the Play button with the same item: the game, in the tab **Play**, from the scene that is open, else the one used last, else the first.
- There is one Play tab. It starts in the pane beside the scene when the window is split, else in front. Starting it again starts the game anew.
- Ctrl+Enter in the Play tab ends it and goes back to the scene. One quiet line under the game says so: "Ctrl+Enter goes back."
- Before it starts, everything is saved, since the game reads the project's files. Something that cannot be saved: the usual question.
- Out of view it pauses. Closing the tab, or opening another project, ends it.

The tab: the game in the middle, fitted into the room, with bars in the background colour. Above it a thin row: Start again, Pause (Go on), One step, the scene's name. No box in a box.

## The engine's side

`live.rs`: `pub struct Live` reads a project folder as `strobe_game::Files`, with `Project::read` and the same `library` the editor uses, and keeps what it has read with its stamp. A file that is broken: the error with its path. `Live` never writes.

`game.rs`: one game on **a thread of its own**, which steps by `Instant` at 60 a second. After a gap of more than a quarter of a second the lost time is dropped. After a step it paints through `World::paint` into a `Painter`; the surface takes the newest finished picture and draws it with the `Board`, as `stage.rs` does. If `stage.rs` cannot serve both, take its shared part out first. The surface is a second GPU renderer, `strobe/game`.

```rust
pub fn game_start(scene: String) -> Result<(), String>
pub fn game_do(what: String)       // JSON: {"do":"stop"|"pause"|"go"|"step"|"restart"}
pub fn game_state() -> String      // {"on","paused","scene","step","used":0.3,"trouble":null|"…"}
```

`used` is the part of a step's time that stepping and painting took. `trouble` is what `News::Trouble` said last; the tab shows it over the lower edge with **Start again**. Ending the game joins the thread; nothing goes on after the tab is closed. Never hold the lock of `OPEN` while the game steps.

`game.ts` is the only file that calls these. It asks for the state 10 times a second while the tab is in view, and not at all otherwise.

## Tests

In Rust: `Live` with a drawing changed outside reads it again at the next start; a broken clip is told with its path; 1,000 starts and stops leave no thread behind.

`Play.test.tsx`, through `scripts/hidden.sh`, on a copy of the example that the test gives a clip whose dot goes across in 24 frames, placed twice, one held:

- Ctrl+Enter opens the tab; `step` goes up; two pictures a third of a second apart differ where the clip is, and not where the held one is.
- Pause: `step` stands still. One step: one more. Start again: near 0.
- Another tab in front: it pauses. Ctrl+Enter: back in the scene, `on` is false.
- Space still runs the timeline on the stage.
- A change that is not saved yet is seen in the game.
- Closing the window while it runs ends the program with exit code 0.
- Pictures at 1500 by 920 and 1000 by 640. Look at them.

By hand: 1,000 clips; write down `used` in the report.

## Left out

Input, buttons, code, errors in code, the console (550), sound (536), reading changed files while it plays (555).

If a `Command` in `src/commands.ts` has the field `outside` by now (069), the new entry says `window` there. If `tabs.ts` has `isFile` (065), the Play tab uses it.

## When you are done

- Quick check while working: `nsh check && scripts/hidden.sh nsh test --target linux Play.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
