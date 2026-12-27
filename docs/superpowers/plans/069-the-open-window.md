# The open window for agents, and nothing missing
<!-- dangle: depends=065,068 -->

Read first: `AGENTS.md`, `docs/design/settings.md`, `docs/design/agents.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-cli/src/tools.rs` and `mcp.rs`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

An agent can see and steer the window that is open: open a file, go to a frame, select, play, change the layout, run any menu entry, take a picture. And a test fails when the window can do something that has no command. Preferences gets **Connect an agent**.

Files: new `ext/strobe-native/src/door.rs`, `lib.rs`, `Cargo.toml`; new `src/door.ts`, `src/commands.ts`, `src/preferences.tsx`, `App.tsx`; new `crates/strobe-cli/src/window.rs`, `tools.rs`, `mcp.rs`; `crates/strobe-core/src/window.json`; `scripts/test.sh`; new `Door.test.tsx`; the template's skill `settings` or `check-your-work` (a short part).

## The door

The window listens on `127.0.0.1`, port 0, with `std::net` on a thread of its own: the same on Linux, Mac and Windows. It writes `open.yaml` (rights 0600) in the state folder: `port`, `token` (32 random letters, new at each start), `pid`, `project`; and removes it when it quits. **Found from the home folder, never from the environment,** which some agents cut short (068).

One line of JSON in, one out, then closed: `{"token":"…","do":"frame","frame":12}`. A wrong token or a line over 1 MB: closed without a word. A second window of Strobe does not take the file away from one that still answers. `preferences.yaml` gets `outside.window` (yes or no, default true, part General: "Agents on this computer may use the open window"); off: no port at all.

Into the window: `pub async fn asked() -> String` on `Studio`. nsh runs an `async fn` of a module as a task and gives a `Promise`; `door.ts` awaits it in a loop, does the thing, and calls `Studio.answer(id, json)`. **Try this first with a function that waits 3 seconds: the window must react meanwhile.** If it does not, ask every 50 ms instead, but only while a caller waits (a flag the look of every second reads would be too slow), and say so in the report. No answer within 10 seconds: "The window is busy or shows a question."

## The tool `window`

| `do` | Fields | |
|---|---|---|
| `state` | | project, tabs, sides, what is in front, frame, selection, playing, layout, whether something is unsaved, the message shown |
| `open`, `close` | `path`, `line`, `side` | also `strobe:preferences` |
| `project` | `folder` | opens it, after saving everything |
| `frame` | `frame`, `path` | |
| `select` | `ids` | |
| `edit` | `commands` | editing commands on the open scene, each an undo step, also `undo` and `redo`. `pointer` is refused |
| `play`, `stop` | `path` | |
| `layout` | `name`, or fields of a layout | |
| `run` | `id` | any entry of `COMMANDS`, by its id. One that is off: "Undo is not possible now." |
| `picture` | `of`: `stage` or `window` | see below |

```sh
strobe window                                    # the state
strobe window open scenes/first-bounce.scene.json
strobe window frame 13
strobe window picture --of window --out /tmp/w.png
```

- Without a window: "Strobe is not open. Everything but window works without it." Never start one.
- The answer comes after the window has done it, with the new state in short.
- **`change`, `write` and `settings` and an open window:** when the window has this project open, `change` and `write` first ask it to save (`save`), so both do not write at once, and ask it afterwards to look (`look`), so the change is seen at once and not after a second. Without an answer in one second they go on as before.
- Over MCP a call without a project takes the one the window has open, after the current folder. `Place::home` is not touched.

**Pictures.** `stage`: the scene as it is on the stage, with what is not saved, through `strobe-export`. `window`: nsh 0.11 has a way only for its tests. On Linux `shot()` in `nsh-platform-linux/src/synth.rs` shows what is needed: on the main thread (`run_on_main_thread`), a `gtk::Snapshot` of the window's child, `renderer().render_texture`, `save_to_png_bytes`. Write our own with the same version of `gtk4` that nsh uses (`cargo tree -i gtk4` must show one). Look whether the nsh in use has a call for it by now, and take that. On Mac and Windows, if there is none: "The whole window cannot be pictured on this system yet. Ask for the stage." Say in the report which it is.

## Nothing missing

Each entry of `COMMANDS` gets `outside: string`, **required by its type**, so `nsh check` fails for a new one without it. It names what does the same without the window:

- `edit:set_tween`: an editing command, a name in `EXAMPLES`;
- `tool:export`: an entry of `TOOLS`. Everything that asks for a name or a place in a dialog has one of these, for a dialog is no use to an agent: `new-doc` and `new-scene` `tool:add`, `new-project` `tool:new`, `export-mp4` `tool:export`;
- `setting:playback.loop`: a setting;
- `window`: it is about the window alone (split, focus, next tab, quit), and `window run` does it.

`window.json` (065) gets the field too. The tests: every name in it exists in `EXAMPLES`, `TOOLS` or `SETTINGS`; every `window` entry can be run by id; nothing with a dialog says `window`. `strobe commands` shows the list under "In the window".

What is no menu entry: search `src/` for `run({ do` and for calls on `Studio` that change something. The first are editing commands and covered by `EXAMPLES`. For the second keep a list in `door.ts`, `CALLS: Record<string, string>`, from the name of the call to what does it outside; a test takes the names from the native module's type file and fails for one that is missing. So a new button cannot be forgotten either.

Add to the skill `nsh-window` one line: a new entry needs `outside`, a new native call a line in `CALLS`.

## Connect an agent

A part of Preferences, after Agents: a sentence, "Any agent that speaks MCP or can run a command can use Strobe.", then one row for each of `strobe mcp --setup --json` with its lines and **Copy**, and "Another agent" with command `strobe` and argument `mcp`. If `strobe` is not on the PATH, say so, with the full path in the lines. Ask `connect.rs` through the native module; do not write the lines twice.

## Tests (`Door.test.tsx`, through `scripts/hidden.sh`)

- The app runs; the test starts the real `strobe` program and goes through every row of the table; pictures of the window after it. `picture` of the window opens and is not empty.
- Type in a document while 200 `state` calls come in: no letter is lost or late. A drag on the stage goes on.
- `change` on the open scene a moment after a change by hand: both are there, no question is shown.
- A wrong token, half a line, a caller that leaves; two windows; `outside.window` off; `open.yaml` left by a crash: "Strobe is not open."
- Over MCP: `strobe_do` with `window` from a server started in `/` with only `HOME` and `PATH`.
- Take `outside` of one entry away, name a tool that does not exist, add a native call: each time the right test fails. Say in the report that you saw it.
- Preferences: Connect an agent, a picture, Copy.

By hand with two agents if they are installed, Hermes being one: "Open the first scene and show me frame 13." What could not be tried goes into the report for the person.

## Left out

Other computers, pressing buttons by place, several windows steered by one call, starting the window.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli && scripts/hidden.sh nsh test --target linux Door.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
