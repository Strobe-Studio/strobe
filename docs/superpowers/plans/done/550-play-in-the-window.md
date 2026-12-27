# Playing with code: input, errors and the console
<!-- dangle: depends=515,551 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/window.md`, `.agents/skills/nsh-window/SKILL.md`, plans 551, 505 and 515 (perhaps in `done/`).

## Goal

The Play tab of 551 runs the real game: with the project's code, the mouse and the keys. A mistake in the code shows the file, the line and what it said, and one press opens it there. After this a small game can be played in Strobe.

Files: new `crates/strobe-code/src/open.rs`; `ext/strobe-native/Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/game.rs`, `src/engine.rs` (goes away, with `Studio.tryEngine` and its test, 061); `src/game.ts`, `src/play.tsx`, `src/tabs.ts`; `docs/design/window.md`; `Play.test.tsx`.

## The engine's side

`open.rs`: `pub fn open(project: &Project, scene: &str) -> Result<Game, Vec<Wrong>>` runs `strobe_code::program`, then `quick::Game::open` with `Live` (551) as its files.

The thread of 551 now owns a `Game` in place of a `World`. The game's **Runtime is made and dropped on that thread**, never the window's (061 showed that this works). A project without code runs the same way, with no modules.

```rust
pub fn game_input(what: String)    // pointer and keys, as strobe_game::Input
// game_state gets "error": {path,line,column,says}|null and "lines": [the new ones]
```

- Pointer and keys: from the native surface itself if nsh hands them to it, else from `onPointer…` and `onKey…` in `play.tsx`. Places are turned into the scene's coordinates, bars taken off. A key or button pressed and let go quickly must not be lost: they wait in a list until the next step.
- Places on the keyboard (`KeyboardEvent.code` or its like) are needed; if nsh gives only letters by layout, use them and say so.
- While the tab has the focus, **all keys go to the game** except those with Ctrl or Cmd. Escape goes to the game too. When the focus goes, every key that is down is let go.
- `goto` to another scene works; the scene's name in the row follows.
- `News::Link`: only a line in the console for now. `News::Sound`: nothing until 536.

## When something is wrong

- **Before it starts** (510's list): the tab shows them as rows: `library/Ball.ts:12  enum makes code of its own. …` with **Open**.
- **While it runs:** the game stops at once. Over its lower edge: **library/Ball.ts:12** "speeed is not defined", the line of code itself, and **Open**, **Go on** (the call is skipped, and the same place is quiet from then on), **Start again**. Open leads to the file; add `openAt(path, line, column)` to `tabs.ts`. Put the cursor there if nsh's editor lets you; if not, open the file, say the line in the footer, and write it in the report (560 needs it).
- A loop without end: the same, after 2 seconds; the window stays alive meanwhile.
- **The console:** a panel below the game that is folded until there is something: lines that code wrote through `host.say`, equal ones counted, at most 1,000 kept, with the place at the right (press opens it), and **Clear**.

## Tests (`Play.test.tsx`, through `scripts/hidden.sh`)

On a copy of the example that the test gives a title scene with a button, `library/Ball.ts` and a level:

- A press on the button changes the scene; a press on the ball calls its `onPress`, and it moves (a console line or `game_state` tells). The same with the window at another size.
- A mistake in `onPress`: the message, Open leads to the file, Go on goes on.
- `while (true) {}`: the message comes, and the tab's buttons react.
- Edited and not yet saved code is what runs.
- 100 starts and ends with code: the program's memory does not keep growing.
- Pictures of the game, a mistake and the console at 1500 by 920 and 1000 by 640. Look at them: no box in a box.
- By hand: 1,000 clips with a small `update`; a step and its drawing should stay under 8 ms in a release build. Write `used` down.

## Left out

`keys` and `pointer` in code (535), sound (536), new code while it plays (555), completion in the code page (560), stopping at a chosen line, saved values (547).

## When you are done

- Quick check while working: `nsh check && scripts/hidden.sh nsh test --target linux Play.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
