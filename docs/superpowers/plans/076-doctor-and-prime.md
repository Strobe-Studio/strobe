# strobe doctor, strobe prime, and completions
<!-- dangle: depends=071,074 -->

Read first: `AGENTS.md`, `docs/design/command-line.md`, `docs/design/agents.md`, `crates/strobe-cli/src/tools.rs`, `main.rs`, `connect.rs`, `skill.rs`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Three small commands that say how things stand. **`strobe doctor`:** when something does not work, what is there and what is not. **`strobe prime`:** what an agent should know at the start of a talk about *this* project. **`strobe completions`:** Tab in the shell.

Files: new `crates/strobe-cli/src/doctor.rs`, `prime.rs`, `completions.rs`; `tools.rs`, `main.rs`; new `tests/doctor.rs`, `tests/prime.rs`; `src/preferences.tsx` (one button); `README.md`.

## doctor

It only looks. It mends nothing, starts nothing, sends nothing and does not use the network. Three marks: `ok`, `..` (a fact), `!!` with a second line that says what to do.

```
strobe 0.4.0

This computer
  ok  graphics card      drew a small picture in 38 ms
  !!  sound              no device was found
                         Everything else works. Rendering writes sound all the same.
Settings
  ok  preferences.yaml   ~/.config/strobe/preferences.yaml
  !!  models.yaml        line 4: result is missing.  See: strobe settings check
Project
  ..  found              /home/me/my-film, above the current folder
  ok  check              nothing found
  ..  history            212 steps, 84 MB
Agents
  ok  Claude Code        skill 0.4.0
  !!  Codex              skill 0.3.1 is older.  Run: strobe skill install
  ..  window             open, with this project
```

- The `strobe` that runs, and whether `strobe` on the PATH is another one. The graphics card and sound: really open them, each in a thread with 5 seconds, so that `doctor` cannot hang on what is broken.
- Settings through `check` of 062, the project through `check` and why this folder was taken, history of 072, agents of 071, the window of 069, `agent.run` and which terminal would open (073).
- `--json`: `{ version, parts: [{ part, name, state, says, hint }] }`. Exit code 0 even with `!!`, for it did its work; `--fail` makes it 1.
- **It can be given to others:** no key, no text out of the project, and the home folder is written `~`. The window has **Copy** for it, in Preferences under General: "Something does not work? Copy what Strobe sees." It copies and sends nothing.
- One entry `doctor` in `TOOLS`. A new part is one function in a list.

## prime

`strobe prime` prints, in this order: the skill of 071 as `strobe skill` does; `strobe project` in short; the open notes, at most 10; what is open and selected in the window, if there is one; what waits for the person (takes, 770, later add theirs). Outside a project: the skill alone and "No project here." At most 160 lines, with what was left out said. `--no-skill` leaves the first part out, for an agent that has it.

Some agents can run a command at the start of each talk. **Strobe writes into nobody's settings;** `strobe prime --setup` prints the lines, as `strobe mcp --setup` does, for Claude Code (`SessionStart` in the settings of the project) and Codex (`hooks.json`). Look both up in their documentation before you write them down. README gets a small table:

| | The agent knows | Good when |
|---|---|---|
| `strobe skill install` | how to use Strobe, once a task calls for it | always |
| `strobe prime` at the start | that, and how this project stands now | you work on one project for weeks |

## completions

`strobe completions bash|zsh|fish|powershell` prints a script. Words and options come from the one list of 067, so nothing is written twice; paths of scenes by asking `strobe files --kind scene`. No crate for it unless it takes our list as it is.

## Tests

1. `doctor` in a home of its own: all well; a broken `models.yaml`; an older skill; no project; no graphics card (a hook). Exit codes with and without `--fail`.
2. A part that hangs is given up after 5 seconds and says so; the others are there.
3. A key is set and the project has words in a document: neither is in the answer, nor the path of the home folder.
4. `doctor` changes no file: compare the home folder before and after.
5. `prime` in the example, with 12 open notes, outside a project, with `--no-skill`; under 160 lines each time and under half a second.
6. The lines of `--setup` parse as JSON.
7. Completions: run each script in its shell if it is there (`bash -n`, `zsh -n`, `fish -n`); in bash, ask for the words after `strobe ch`. A new entry in the list turns up by itself.
8. A picture of Preferences with the button.

## Left out

Mending things, sending reports, looking for a newer Strobe, hooks written by Strobe itself.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test doctor --test prime`.
- Every test above exists and passes. Look at the pictures you made, if there are any.
- Say plainly what you did not test. Do nothing from "Left out".
