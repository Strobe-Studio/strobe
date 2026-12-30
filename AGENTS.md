# Strobe

**Flash for the AI era:** a free desktop app where anyone can create 2D animations, cartoons, interactive websites, games and experiences, through natural language and traditional visual editing together. Both ways count the same: whatever an agent makes, a person can change by hand. Read this first, whichever agent you are. People read `README.md`; the direction is in `docs/plan.md`.

## Rules

- **Three languages, three jobs.** Rust is the engine. TSX (nsh) describes the window and nothing else. A game's own logic is TypeScript.
- A project is a plain folder that people and agents can edit from outside. Never put anything in it that only Strobe can read, and never lose an outside edit: check the file's stamp before writing.
- 2D only. Vector shapes and tweens are the default look; pixel art is a choice.
- The window never uses function keys as shortcuts. The list is in `docs/design/window.md`.
- Whatever the window can do, the `strobe` command and MCP can do too. A new feature adds its settings and commands to the one list of each: `docs/design/settings.md`. (Plans 062 to 069 build these lists.)
- What people or agents write by hand (settings, scenes, clips, boards, maps, songs, layered sounds, play scripts, text styles) is YAML, read and changed only through `yaml.rs` of `strobe-core`, which keeps comments. It must be easy enough for a small model: few quotes and brackets, and a mistake is named with its line. Old projects may still have scenes and clips as JSON; `strobe to-yaml` changes them over. Only programs exchange JSON, and finished games contain it. Why: `docs/design/settings.md`.
- Words on screen are short and plain. Errors say what happened and what to do.
- No cost, rights or safety features; those are the user's business.
- The editor is AGPL-3.0. `strobe-player`, `strobe-gpu`, `strobe-sound`, `strobe-table`, `strobe-map` and `strobe-game` ship inside people's games, so they are Apache-2.0 and must not depend on `strobe-core`.
- Write your own code. Do not copy from other editors.
- Do not commit, push or change branches unless you were asked to.

## Where things are

| Path | What |
|---|---|
| `crates/strobe-player` | The scene format, tweens and drawing. Everything a finished game needs. |
| `crates/strobe-gpu` | Draws a scene with the graphics card. |
| `crates/strobe-sound` | Reads, mixes and plays sound, for the speaker and for videos alike. No system packages needed. |
| `crates/strobe-table` | Reads tables: a CSV's text in, cells out. Depends on nothing. |
| `crates/strobe-map` | Maps made of tiles and their tile sets, where a tile is on the screen and what is in front. `map.rs` of `strobe-player` draws them. `maps.rs` of `strobe-core` reads and writes their YAML. |
| `crates/strobe-game` | A running game: clips that play, stop and move on their own. With the feature `quick` also their TypeScript, through `js/strobe.js`. |
| `crates/strobe-core` | The editor without a window: projects, commands, undo, saving. |
| `crates/strobe-code` | A project's TypeScript as JavaScript modules, with mistakes at their line and column, and opened as a game or played by a script. It also runs a project's tests. Never part of a finished game. |
| `crates/strobe-export` | Renders pictures and videos, for the command and the window. |
| `crates/strobe-cli` | The `strobe` command. |
| `ext/strobe-native` | Joins the engine to the window. Keep it thin. |
| `App.tsx`, `src/` | The window. `src/studio.ts` holds what is open, and `src/point.ts` says what is meant. `src/notes.ts` has the notes at their places. `src/markdown.tsx` is the page of documents, and `src/markdown-tables.ts` changes their tables as text. |
| `examples/first-bounce` | The example project, also used by the tests. |
| `docs/design/` | `window.md` is the contract for the window; `ui-mockup.html` is the picture of it. |
| `docs/superpowers/plans/` | Small plans, one goal each, ready for an agent. |

## Commands

```sh
export PATH=$HOME/.local/bin:$PATH       # where nsh is
bin/test                                 # the gate: engine tests, then the real window, silent
bin/test engine                          # engine only; bin/test Play: only Play.test.tsx
bin/check                                # everything compiles, types of the window; no tests
bin/shot out.png --open level-1          # a picture of the window, without showing it
bin/strobe check                         # the strobe command from the code as it is now
bin/strobe settings list                 # every setting, what it takes and where it comes from
bin/hidden <command>                     # runs a command whose windows nobody should see
```

`bin/dev` starts the app on the person's screen and `bin/ship` publishes a version: both are for the person. A new script goes into `bin/`, without an ending in its name, and says at its top what it does.

A full `bin/test` (and so `.dangle/hooks/gate`) takes about 35 minutes, mostly the window tests. When a command tool has a timeout, give it at least 3600 seconds, or run it in the background and poll; 30 minutes cuts it off.

**Do not open windows on the user's screen.** Put `bin/hidden` before anything that opens one, such as `bin/hidden nsh test --target linux App.test.tsx`. It runs on a screen nobody sees (it needs `sway`, and `wtype` for a real key), and screenshots work as usual. `bin/test` does this by itself. `STROBE_SHOW=1` shows the windows.

The first window build compiles the native part and takes about ten minutes. Later ones are quick. Set `STROBE_MUTE=1` whenever you start the app or its tests yourself, and `STROBE_PROJECT=<copy of a project>` so you never write to the example.

`bin/test` sets `STROBE_CONFIG`, `STROBE_STATE` and `STROBE_HISTORY` to folders of its own, so no test reads or writes the person's settings or fills their history. The window's tests get `STROBE_STATE=fresh`: each start of the app has a new state folder, with its settings in it, and goes on in the one that its storage names. Set them yourself when you run a test or the app without it.

Work is done when `bin/test` passes and you have looked at a screenshot of what you changed. Say plainly what you did not test.

## Skills

Read the file before you start that kind of work.

| When | Read |
|---|---|
| Changing anything in the window | `.agents/skills/nsh-window/SKILL.md` |
| Changing the scene format or an editing command | `.agents/skills/scene-format/SKILL.md` |
| Checking your work, taking screenshots | `.agents/skills/verify/SKILL.md` |
| Writing a plan for another agent | `.agents/skills/write-plan/SKILL.md` |
