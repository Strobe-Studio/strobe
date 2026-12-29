# Copy for AI, and Open my agent
<!-- dangle: depends=069,547 -->

Read first: `AGENTS.md`, `docs/design/agents.md`, `docs/design/window.md`, `docs/design/settings.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `src/commands.ts`, `src/door.ts` (069). Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

The person works with the agent they already have. **Copy for AI** copies which thing is meant, in words an agent understands, to be pasted into any talk. **Open my agent** starts the person's own command in their own terminal, in the project's folder. Nothing more: no terminal in Strobe, no talk, nothing sent.

Files: new `src/point.ts`, `src/hand-over.tsx`; `src/commands.ts`, `src/door.ts`, the menus of Files, stage, timeline and documents, `src/preferences.tsx`; new `crates/strobe-core/src/terminal.rs`; `settings.rs`; `ext/strobe-native/src/lib.rs`; `crates/strobe-cli/src/window.rs`; `docs/design/window.md`; new `Point.test.tsx`.

## Copy for AI

`point.ts`: `export function pointed(): string` says what is in front and selected. `COMMANDS` gets `copy-for-ai`, "Copy for AI", in Edit after Copy and in the right click menus; try `mod+shift+c` and look in `docs/design/window.md` that it is free.

| Selected | Copied |
|---|---|
| shapes | `/home/me/my-film: scenes/title.scene.yaml, frame 13, layer Sky: "sun" (shape-4)` |
| more than 5 shapes | the first 5 and "and 12 more" |
| frames | `/home/me/my-film: scenes/title.scene.yaml, frames 12 to 15, layer Ball` |
| words in a document or code | `/home/me/my-film: docs/story.md, lines 12 to 14: "It hits the ground"`, at most 200 letters of them |
| a file or several in Files, a clip | the project and the paths |
| a problem in the footer's list, an error in the Play tab | its place and its sentence |
| nothing | the open file, and the frame if it has one |

One line, no Markdown, no explanation. The project's full path is always first, because the agent may run elsewhere. After copying, the footer says "Copied for AI" for two seconds.

The `state` of `strobe window` gets the same text as `pointed`, so an agent that can ask does not need the copying. A test compares the two for every row.

## Open my agent

Settings, both yours, part "Agents" of Preferences, above **Connect an agent**:

| Name | Takes | Left out |
|---|---|---|
| `agent.run` | a command, such as `claude` | nothing is set: the button asks |
| `agent.terminal` | the terminal's command with `{folder}` and `{run}`, such as `foot -D {folder} {run}` | the computer's own terminal |

`COMMANDS` gets `open-agent`, "Open my agent", in the menu under File beside "Show in file manager" and in the finder (Ctrl+K); no shortcut at first, and no button that is always there. With nothing set it opens Preferences at that field, with "Which command starts your agent? For example: claude, codex, opencode, hermes." `agent.run` in a project's `strobe.yaml` is a mistake with the usual sentence: a project never says what to run.

`terminal.rs`: `pub fn open(folder: &Path, run: &[String], terminal: Option<&str>) -> Result<(), String>`, started free of Strobe, so that it lives on when Strobe quits.

- **Linux:** `agent.terminal`; else `xdg-terminal-exec --dir=<folder> <run…>` if it is on the PATH; else `$TERMINAL -e`, started in the folder; else the sentence below.
- **Mac:** a small `.command` file in the temporary folder that goes to the folder and runs the command, given to `open`.
- **Windows:** `wt -d <folder> <run…>` if it is there, else `cmd /c start` with `cmd /k`, in the folder.
- Folder and words are handed over as arguments, never put together into a line for a shell; where a file must be written (Mac), each is quoted. Folders with spaces, quotes and `$` are in the tests.
- It fails: "No terminal was found. Set agent.terminal in Preferences, such as: foot -D {folder} {run}".

`outside` in `COMMANDS` (069): `window` for both. **Open my agent is refused through the door**, as is setting `agent.run` and `agent.terminal` by `run`: an agent that wants another agent can start one itself.

## Give this to your agent

`hand-over.tsx`: a small part that later pages use (notes 074, takes 775, jobs 780 and 782, songs 364, sounds 306). It gets a text and shows it on a quiet plate that can be selected, with **Copy** and **Open my agent**. After Copy: "Paste it into your agent." Open my agent copies first, then opens. Nothing uses it yet but the test page; 074 is the first.

## Tests (`Point.test.tsx`, through `bin/hidden`)

1. Each row of the table, from the real selection; the same text in `strobe window --json`.
2. The paths and ids in it are right: hand the scene, frame and id to `strobe look` and find the shape.
3. Open my agent with `agent.terminal` set to a small program of the test that writes down its folder and words: a folder named `my "odd" $film`; a command of three words; Strobe quits and the program goes on. **Never open a real terminal in a test.**
4. Nothing set; the program is not there; `agent.run` in `strobe.yaml`; both refused through the door.
5. In Rust, without a system: what would be started on each of the three systems, as a list of words.
6. The plate, Preferences and a right click menu as pictures.

Mac and Windows are only tested as words here. Say so in the report.

## Left out

A terminal inside Strobe, a talk, handing over a first sentence to the agent, knowing whether an agent runs, several agents to choose from.

## When you are done

- Quick check while working: `bin/hidden nsh test --target linux Point.test.tsx`.
- Every test above exists and passes. Look at the pictures you made, if there are any.
- Say plainly what you did not test. Do nothing from "Left out".
