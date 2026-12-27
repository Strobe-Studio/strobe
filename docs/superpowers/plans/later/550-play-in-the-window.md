# Playing the game in the window
<!-- dangle: depends=545 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/window.md` and `.agents/skills/nsh-window/SKILL.md`.

## Goal

**Play** runs the real game in a tab of its own, from the scene that is open, with keys, mouse, sound and code. A mistake in the code shows the file, the line and what it said, and one press opens it there.

Files: new `crates/strobe-code/src/live.rs` (a project as `Files`); `ext/strobe-native/Cargo.toml`, `Cargo.lock`, `src/lib.rs`, new `src/game.rs`; new `src/game.ts`, new `src/play.tsx`; `src/tabs.ts`, `src/pages.tsx` or `src/panes.tsx`, `src/commands.ts`; `docs/design/window.md`; new `Play.test.tsx`.

**About two engines in one program.** The window itself runs in `quickjs-jit`. The native module must use the very same version (515), so that Cargo builds it once, and the game gets a **Runtime of its own** on a thread of its own, never the window's. Try this first, before any page: an empty module that runs `1 + 1` in its own Runtime, in `nsh test` and in a built app. If the program does not link or crashes, stop and report which symbols clash; do not work around it with another version.

## Two kinds of playing

- **Space** stays as it is: it runs the timeline on the stage, for looking at an animation.
- **Ctrl+Enter** and the **Play** button in the top row: the game, in the tab **Play**. For a project without code, buttons or frame actions the button does what Space does. The button's small arrow offers: Play from this scene (what the button does), Play from the start, Start again.

The tab: the game in the middle, fitted, with bars in the background colour; above it, in the tab's own thin row: Start again, Pause, One step, Sound, the scene's name, and a dots menu, where later plans add things. There is one Play tab. It starts in the pane beside the scene when the window is split, else in front.

- While it has the focus, **all keys go to the game** except those with Ctrl or Cmd. Escape goes to the game too; Ctrl+Enter stops it and goes back to the scene. Say it once under the game: "Ctrl+Enter goes back."
- Out of view it pauses. Closing the tab ends it.
- Before it starts, everything is saved, since the game reads the project's files. Something that cannot be saved: the usual question.

## The engine's side

`live.rs`: `pub struct Live` reads a project folder as `strobe_game::Files`, with the same functions the editor uses for a scene's library, and keeps what it has read with its stamp. `pub fn open(project: &Project, scene: &str) -> Result<Game, Vec<Wrong>>` runs `strobe_code::program` and then `quick::Game::open`.

`game.rs` in the native module: one game, on its own thread, which steps at the game's rate by `Instant`. The stage-like surface asks for the newest picture: after each step the thread paints with `Painter::living` and hands over the vertices through a double buffer; drawing is the code of `stage.rs`. If `stage.rs` cannot be used for both, take its shared part out first.

```rust
pub fn game_start(scene: String, from: String) -> Result<(), String>   // "from": JSON, empty for now
pub fn game_do(what: String)       // JSON: {"do":"stop"|"pause"|"go"|"step"|"restart"|"mute"}
pub fn game_input(what: String)    // pointer and keys, as strobe_game::Input
pub fn game_state() -> String      // {"on","paused","scene","step","error":{…}|null,"lines":[…new ones],"used":0.3}
```

Pointer and keys: from the native surface itself if nsh hands them to it, else from `onPointer…` and `onKey…` in `play.tsx`. A key pressed and let go quickly must not be lost. `KeyboardEvent.code` or its like is needed; if nsh gives only letters by layout, use them and say so.

Saved values (545): `.strobe/play/saves/`, with `play/` in `.strobe/.gitignore`, so trying a game never touches a player's own. In the dots menu: **Forget saved values**.

## When something is wrong

- **Before it starts** (510's list): the tab shows them as rows: `library/Ball.ts:12  enum makes code of its own. …` with **Open**.
- **While it runs:** the game stops at once. Over its lower edge: **library/Ball.ts:12** "speeed is not defined", the line of code itself, and **Open**, **Go on** (the call is skipped, and the same place is quiet from then on), **Start again**. Open puts the cursor on that line and column in the code page; add `openAt(path, line, column)` to `tabs.ts`.
- A loop without end: the same, after 2 seconds; the window stays alive meanwhile. Test it.
- **The console:** a panel below the game that is folded until there is something: lines from `console.log` and `game.say`, equal ones counted, at most 1,000 kept, with the place at the right (press opens it), and **Clear**.

## Tests (`Play.test.tsx`, through `scripts/hidden.sh`)

On a copy of the example that the test gives a title scene with a button, `library/Ball.ts` and a level:

- Ctrl+Enter opens Play; a click on the button changes the scene; holding the right arrow moves the ball (read `game_state` or a console line that the game writes).
- `Space` in the game does not start the timeline. Ctrl+Enter comes back to the scene.
- A mistake in `onPress`: the message, Open leads to line and column, Go on goes on.
- `while (true) {}`: the message comes, and the tab's buttons react.
- Edited and not yet saved code is what runs.
- Pictures of the game, a mistake and the console at 1500 by 920 and 1000 by 640. Look at them: no box in a box.
- In Rust: `Live` with a drawing changed outside reads it again at the next start.
- 1,000 clips: a step and its drawing under 8 ms; `used` in `game_state` is that part of the time.

## Left out

New code while it plays (555), stopping at a chosen line, looking into variables, recording, playing in two windows.

## When you are done

- Quick check while working: `nsh check && scripts/hidden.sh nsh test --target linux Play.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
