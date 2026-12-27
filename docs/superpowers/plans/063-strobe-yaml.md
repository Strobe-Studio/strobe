# strobe.yaml in place of strobe.json
<!-- dangle: depends=062 -->

Read first: `AGENTS.md`, `docs/design/settings.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A project's own settings lie in `strobe.yaml`. New projects start with it. A project with `strobe.json` opens as before and is changed over once, by the window and by the command. Nothing in it is lost.

Files: `crates/strobe-core/src/project.rs`, `settings.rs`, `check.rs`, `tests/editing.rs`, new `tests/changing_over.rs`; `crates/strobe-cli/src/flash.rs`; the template's `AGENTS.md` and `project-layout`; `examples/first-bounce` (`strobe.json` becomes `strobe.yaml` if it has one, else it gets one).

Look first for every place that names the file: `grep -rn "strobe\.json" --include=*.rs --include=*.ts --include=*.tsx --include=*.md --include=*.sh . | grep -v superpowers`. Outside `project.rs` nothing may name either file: they ask `project.rs`.

## New projects

```yaml
# Settings of this project. "strobe settings" lists what else can stand here.
strobe: 1
name: First bounce
```

`Project::create` and the Flash import write it with one function, `Project::starter(name)`. The name goes through `yaml::text`, since a folder may be called `no` or `2: the end`.

`SETTINGS` gets `name` (project only) and `strobe` is known without being a setting. `Project::name()` gives `name` from the file, else the folder's name as today. A name of only spaces counts as none.

## Changing over

In `Project::open`, before anything reads the file:

1. `strobe.yaml` is there: it counts. If `strobe.json` is there too and says the same, it is what a crash left: remove it. If it says something else, leave both; `strobe check` says "strobe.json: is not used any more, strobe.yaml is. Look whether something in it is missing there, then delete it."
2. Only `strobe.json`: read it. Not JSON, or no object: leave it, work with the defaults, and the finding names the line. Nothing is written.
3. Write `strobe.yaml` with `yaml::text` of the same value, names in the same order, unknown ones too, through `add`, which never replaces a file.
4. Read it back from the disk. Is it the same value, remove `strobe.json`. If not, or if it cannot be written (a folder that may only be read), take the new file away again and work from the old one. That is no error: the project opens.

`Project::around` looks for either file going up, and the sentence becomes "This is not in a Strobe project: there is no strobe.yaml." Say it once when it happens: the window with a message "strobe.json is now strobe.yaml.", the command on stderr. `Project::open` of a folder with neither does nothing new.

An older Strobe cannot open the changed project. That is accepted: there has been no release.

## Tests

- A new project: the file, `strobe check` prints nothing, the name of a folder called `1.10`, `no` and `a: b #c`.
- Changing over: name only; lists in objects, numbers such as 1.0 and 1e9, `null`, empty objects and lists, texts with line breaks, names Strobe does not know, 5 levels deep. The value is equal and the old file gone. Opening again changes no byte.
- Both files, equal and different. Broken JSON stays. A folder without the right to write opens, and holds what it held (skip the test for the user root).
- A crash after step 3 (call the inner function with a hook): the next opening ends it.
- `strobe check`, `render` and `settings get name` from a folder inside an old project.
- `strobe settings set scene.speed 12 --here` writes into the file and keeps the comment.
- The window: a copy of the example with `strobe.json` opens and shows the message; the title is the `name`.

In `docs/design/publish.md` and `game-code.md` the examples already say `strobe.yaml`.

## Left out

The settings of games (410), using `scene.*` in the window (064).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core -p strobe-cli`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
