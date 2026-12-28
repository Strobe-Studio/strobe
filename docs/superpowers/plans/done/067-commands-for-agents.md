# One list of commands, in the shell
<!-- dangle: depends=063 -->

Read first: `AGENTS.md`, `docs/design/agents.md`, `docs/design/settings.md` ("Adding a setting or a command"), `docs/design/command-line.md` (all of it: it is the manner of every command here), `.agents/skills/verify/SKILL.md`, `crates/strobe-core/src/editor.rs` (`Command`), `crates/strobe-cli/src/main.rs` and `render.rs`, `crates/strobe-core/template/.agents/skills/`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

An agent in a terminal can look at a project, a scene and a frame in short, make and read files, change a scene with the same commands the window uses, see a picture of the result, export, and change settings. All of it is one list, which 068 puts behind MCP. **Adding a command later is one entry in it.** It carries out "The rule" of `docs/design/agents.md`: an agent from outside can do everything the window can. Strobe has no agent of its own, so this list is how every agent works.

Files: `crates/strobe-cli/Cargo.toml` (also a library, `[lib] path = "src/lib.rs"`), new `src/lib.rs` (`pub mod tools; pub mod render; pub mod flash; pub mod settings;`), new `src/tools.rs`, `src/main.rs`, new `tests/tools.rs`; new `crates/strobe-core/src/summary.rs`, `editor.rs` (`EXAMPLES`); the template's `check-your-work` and `scenes` skills.

## The list

```rust
pub struct Tool { pub name: &'static str, pub about: &'static str, pub input: fn() -> Value, pub example: &'static str,
                  pub group: Group, pub changes: bool, pub front: bool, pub args: &'static [&'static str],
                  pub shell: &'static [&'static str], pub more: &'static str, pub run: fn(&Place, Value) -> Result<Answer, Wrong> }
/// Where the work happens.
pub struct Place { pub project: Option<Project> }
pub struct Answer { pub text: String, pub data: Option<Value>, pub pictures: Vec<PathBuf> }
pub const TOOLS: &[Tool];
pub struct Wrong { pub code: &'static str, pub message: String, pub hint: Option<String> }   // From<String> gives the code "failed"
pub fn call(place: &Place, name: &str, input: Value) -> Result<Answer, Wrong>;
```

- `input()` is a JSON Schema written by hand with `json!`; unknown fields are an error that lists the known ones. `example` is a JSON input that works on the example project; a test runs each.
- `group` is where it stands in the help: Look, Change, Make, Play and test, Agents, Set up. `shell` holds two or three examples as one types them, for its help page. `more` is what stands at the end of that page.
- `front`: over MCP the tool is one of its own; the others are found through `commands` and run through `do` (068). Keep `front` for what an agent needs in nearly every task, at most 9 in all.
- `args`: which fields may stand without `--name` in the shell, in order. Nothing is kept between two calls.

| Tool | front | Input | Does |
|---|---|---|---|
| `project` | yes | | name, how many files of each kind, the documents with their first heading, the scenes with size and length, how many things `check` finds |
| `look` | yes | `path`, `frame`, `all` | a scene in short; with `frame` the shapes on that frame |
| `change` | yes | `path`, `commands` | runs editing commands in order, saves, says what is different |
| `picture` | yes | `path`, `frames`, `width`, `out` | a PNG: one frame, or several in rows with their numbers |
| `check` | yes | `path` | the findings of `strobe check`, for all or one file |
| `commands` | yes | `about` | every tool, editing command and setting whose name or sentence has the words |
| `files` | | `kind`, `in` | paths, one per line |
| `read`, `write` | | `path`; `text`, `stamp` | a text file of the project, for agents that have no files of their own. `read` gives the stamp; `write` with an old one is refused. Without a stamp only a new file is written |
| `add` | | `kind` (scene, doc), `name` | what New does in the window, with `scene.*` of the settings |
| `new` | | `folder` | a new project |
| `import` | | `file`, `folder`, `from`, `to` | a Flash film as a project |
| `export` | | `path`, `out`, `from`, `to`, `width`, `wait` | a picture or a video. `"wait": false` starts it in a process of its own and answers at once; `<out>.log` says how far it is, and at the end "done" or what went wrong |
| `settings` | | `do` (list, get, set, unset, check, example, files), `name`, `value`, `here`, `about` | what `strobe settings` (062) does, keys never shown |

Later plans add theirs: `test` (566, front), `play` (567), `window` (069), `skill` (071), `history` (072), `notes` (074), tables, sounds, boards, takes, `make`.

## In the shell

```sh
strobe project
strobe files --kind scene
strobe look scenes/first-bounce.scene.yaml --frame 13
strobe change scenes/first-bounce.scene.yaml '{"do":"set_frame","frame":13}' '{"do":"select","ids":["ball"]}' '{"do":"place","h":40}'
strobe change scenes/first-bounce.scene.yaml -          # commands from standard input, one per line
strobe picture scenes/first-bounce.scene.yaml --frames 11-16 --width 480 --out /tmp/look.png
strobe commands tween
strobe commands --json                                  # everything, for a program
strobe do look '{"path":"scenes/first-bounce.scene.yaml","frame":13}'
```

- **The shell's options come from the schema,** so a new tool needs no line in `main.rs`: `--frame 13` is the field `frame`, read as its type; a list takes several words; yes or no needs no value. `strobe help <tool>` prints them. `strobe do <tool> <json>` takes the input as MCP does.
- `--json` after any of them prints `data` in place of `text`. `--project <folder>` before or after says which project; without it, the one around where one stands. Without `--out` a picture goes to the system's temporary folder and its path is printed.
- `strobe new`, `check`, `render`, `play`, `to-yaml`, `import-swf`, `import-fla` and `settings` keep their words and options; the tools call the same functions. **The one long `HELP` in `main.rs` goes:** each of these gets an entry with a sentence, its options, examples and `more`, so that help, the nearest word and completions (076) come from one place for all commands.

**Manners,** from `docs/design/command-line.md`. As it is today: `strobe chek` and `strobe --version` print the whole help with exit code 1, so does `strobe -h`, `strobe check --foo` takes `--foo` for a folder, and `strobe settings list | head -1` ends in a panic. After this plan:

- Help on one screen, in groups; `strobe help change`, `strobe change --help` and `-h` are the same page. `--version` and `-V`.
- A wrong word: the nearest one, and exit code 2. The nearest is found as `settings.rs` finds the nearest setting; use that function.
- Exit codes 0, 1 and 2. `Wrong` as sentence and hint on stderr, or as JSON with `--json`.
- Every field that holds text can be given by `--<field>-file` or `-`; both at once is a mistake.
- `files`, `commands` and `look` say how much they left out, with the command that gives the rest; as data `truncated` and `total`.
- `--try` with `change`, `write` and `to-yaml`: what would be different, and nothing is written. As a field of the tool: `try`.
- Output through one function that ends quietly when the reader is gone; no `println!` in what the tools reach (068 needs that too).

`commands` without words, as text: one line for each tool, then the names of the editing commands and the parts of the settings, under 80 lines. With words: name, sentence, fields, example of what fits. As `data`: all, `{ tools: [{ name, about, input, example, changes }], editing: [{ do, about, example }], settings: [...], window: [...] }`; `window` is `window.json` (065) if it is there.

## look

At most about 60 lines, whatever the size of the scene:

```
First bounce, 1280 by 720, 48 frames at 24 a second (2.0 s)
Layers, front first:
  Ball      layer-2   keys 1 (in) 12 13 (out) 48     1 shape
  Ground    layer-1   key 1                          2 shapes
Sound: audio/bounce.wav at 12
```

More than 12 keys on a layer: the first 5, "… 4,981 more …", the last 2. With `frame`: every shape on that frame in one line: id, name, kind, place, size, turn, colors, and "between keys 1 and 12". What is inside a group or a shape stands indented under it. `all` lifts the limits. Put this in `summary.rs` as `pub fn scene(&Scene) -> String` and `pub fn frame(&Scene, u32) -> String`. Clips (050, 060) show their file, their name and what they set. Labels, texts and sounds are added by the plans that bring them (200, 300).

## change

1. Open an `Editor` on the file, run each command, stop at the first error. The error names the command by its number: "Command 2: there is no shape called \"bal\"." Then nothing is saved.
2. Save with the stamp. When the file changed in the meantime, open it again and run all commands once more; when that fails too, say that the file is being changed by someone else.
3. Answer with what is different, from comparing the scene before and after: "Frame 13 on Ball: ball is 40 high (was 84)." At most 20 lines. `summary::difference(&Scene, &Scene) -> Vec<Difference>` with `Difference { layer, frame, id, says }`; plans 072 and 755 use it too.

`pointer`, `undo`, `redo`, `save`, `reload`, `overwrite` and `state` make no sense here; `change` refuses them with that reason.

## The examples stay true

`EXAMPLES: &[(&str, &str)]` in `editor.rs` has one JSON example and one short sentence for every command. A test parses each. Another test makes sure none is missing: parse `{"do":"?"}`; serde's error lists every name; each must be in `EXAMPLES`. So a later plan that adds a command must add its example.

## Tests

1. The shell examples above, on a copy of `examples/first-bounce` (as `crates/strobe-cli/tests/check.rs` does it).
2. A wrong second command leaves the file untouched, byte for byte.
3. The file changes between opening and saving (call the inner function with a hook): both changes are in the file.
4. `look` on a scene with 5,000 keys gives under 60 lines and takes under half a second.
5. `picture` with `11-16` gives a picture 3 frames wide and 2 high. Look at it: the numbers can be read.
6. Every tool: its example works; an unknown field is refused and the known ones named; every field of the schema can be given in the shell. At most 9 are `front`.
7. `write` with an old stamp; a path out of the project; a picture as text. `export` with `"wait": false` on a two-second scene: the answer within a second, then the file and "done".
8. A key set in `keys.yaml` (if 066 is in) is in no answer. A tool that needs a project, outside of one: "Which project? Say it with --project <folder>."

In the skills: `strobe look` comes before reading a scene file, and show `change` and `picture --frames`.

9. **Manners:** each line of "As it is today" above, with the new answer and exit code. A test goes through all commands: each is in exactly one group, each has a sentence, each option has one, and every example on every help page runs on a copy of the example project. `strobe help` has at most 40 lines of at most 100 letters.
10. `strobe commands | head -1` a hundred times: never a panic, nothing on stderr.
11. `write` with text from a file and from the pipe that holds quotes, `$`, backticks and an empty last line: it arrives byte for byte.
12. `change --try` leaves the file untouched and says the same as `change` after it.

## Left out

MCP (068), the open window (069), tests (566), notes, takes, references and models (each adds its own tool later).

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".
