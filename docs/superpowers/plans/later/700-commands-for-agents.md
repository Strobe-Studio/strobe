# One list of commands, in the shell

<!-- dangle: depends=190 -->

Carries out "Two ways in, one set of commands" of `docs/design/agents.md`, the shell half. Plan 710 puts the same list behind MCP.

**Goal:** an agent in a terminal can look at a project, a scene and a frame in short, change a scene with the same commands the window uses, and see a picture of the result.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `crates/strobe-core/src/editor.rs` (`Command`), `crates/strobe-cli/src/main.rs` and `render.rs`, `crates/strobe-core/template/.agents/skills/`.

## Files

| File | What |
|---|---|
| `crates/strobe-cli/Cargo.toml` | also a library: `[lib] path = "src/lib.rs"` |
| `crates/strobe-cli/src/lib.rs` | `pub mod tools; pub mod render; pub mod flash;` |
| `crates/strobe-cli/src/tools.rs` | the list, and what each does |
| `crates/strobe-cli/src/main.rs` | the shell's door |
| `crates/strobe-core/src/summary.rs` | short descriptions of files |
| `crates/strobe-core/src/editor.rs` | `pub const EXAMPLES` |
| `crates/strobe-cli/tests/tools.rs` | tests |
| the template's `check-your-work` and `scenes` skills | how to use it |

## The list

```rust
pub struct Tool { pub name: &'static str, pub about: &'static str, pub input: fn() -> Value, pub changes: bool,
                  run: fn(&Place, Value) -> Result<Answer, String> }
/// Where the work happens. home is the project the person has open; it differs from project in an agent's own copy.
pub struct Place { pub project: Project, pub home: Project, pub agent: Option<String> }
pub struct Answer { pub text: String, pub data: Option<Value>, pub pictures: Vec<PathBuf> }
pub const TOOLS: &[Tool];
pub fn call(place: &Place, name: &str, input: Value) -> Result<Answer, String>;
```

`input()` is a JSON Schema written by hand with `json!`; unknown fields are an error that lists the known ones. Nothing is kept between two calls. `home` and `agent` are used by later plans.

| Tool | Input | Answers |
|---|---|---|
| `project` | none | name, how many files of each kind, the documents with their first heading, the scenes with size and length, how many things `check` finds |
| `files` | `kind`, `in` | paths, one per line |
| `look` | `path`, `frame`, `all` | a scene or clip in short; with `frame` the shapes on that frame |
| `change` | `path`, `commands` | runs editing commands in order, saves, says what is different |
| `picture` | `path`, `frames`, `width` | a PNG: one frame, or several in rows with their numbers |
| `check` | `path` | the findings of `strobe check`, for all or one file |
| `test` | `words`, `only`, `seed` | what `strobe test` (566) says, for all or for the tests the words choose |
| `commands` | `about` | the editing commands, each with an example |

## In the shell

```sh
strobe project
strobe files --kind scene
strobe look scenes/first-bounce.scene.json --frame 13
strobe change scenes/first-bounce.scene.json '{"do":"set_frame","frame":13}' '{"do":"select","ids":["ball"]}' '{"do":"place","h":40}'
strobe change scenes/first-bounce.scene.json -          # commands from standard input, one per line
strobe picture scenes/first-bounce.scene.json --frames 11-16 --width 480 --out /tmp/look.png
strobe commands
```

- `--json` after any of them prints `data` in place of `text`. Without `--out`, a picture goes to the system's temporary folder and its path is printed.
- They work from anywhere inside a project, as `strobe check` does. Paths count from the project's folder or from where one stands.
- `strobe render`, `new`, `check`, `test`, `play` and `import-swf` stay as they are. The tool `test` calls the same `strobe_code::tests::run` and prints nothing itself.
- **`test` answers shortly,** since an agent reads it after every change: all well is one line; else the sum and at most 10 failures of at most 4 lines each, then "and 12 more. Choose with words." `data` has all of them. It takes at most 120 seconds, and then says what did not run. Its `about`: "Run the project's tests. Do this after changing code, a level or a table." It changes nothing (`changes: false`), and it has no way to accept a kept picture (568): that is a command in the shell.
- Exit code 0, or 1 with one line on stderr that says what to do.

## look

At most about 60 lines, whatever the size of the scene:

```
First bounce, 1280 by 720, 48 frames at 24 a second (2.0 s)
Layers, front first:
  Ball      layer-2   keys 1 (in) 12 13 (out) 48     1 shape
  Ground    layer-1   key 1                          2 shapes
Sound: audio/bounce.wav at 12
Labels: up 1, over 5
```

More than 12 keys on a layer: the first 5, "… 4,981 more …", the last 2. With `frame`: every shape on that frame in one line: id, name, kind, place, size, turn, colors, and "between keys 1 and 12". What is inside a group or a shape stands indented under it. `all` lifts the limits. Put this in `summary.rs` as `pub fn scene(&Scene) -> String` and `pub fn frame(&Scene, u32) -> String`.

A text shape (200) is shown as `words, style Title, "Press Play…"` with at most 40 letters, and `summary::difference` tells changed words and styles.

## change

1. Open an `Editor` on the file, run each command, stop at the first error. The error names the command by its number: "Command 2: there is no shape called \"bal\"." Then nothing is saved.
2. Save with the stamp. When the file changed in the meantime, open it again and run all commands once more; when that fails too, say that the file is being changed by someone else.
3. Answer with what is different, from comparing the scene before and after: "Frame 13 on Ball: ball is 40 high (was 84)." At most 20 lines. `summary::difference(&Scene, &Scene) -> Vec<Difference>` with `Difference { layer, frame, id, says }`; plans 730 and 755 use it too.

`pointer`, `undo`, `redo`, `save`, `reload`, `overwrite` and `state` make no sense here; `change` refuses them with that reason.

## The examples stay true

`EXAMPLES: &[(&str, &str)]` in `editor.rs` has one JSON example and one short sentence for every command. A test parses each. Another test makes sure none is missing: parse `{"do":"?"}`; serde's error lists every name; each must be in `EXAMPLES`. So a later plan that adds a command must add its example.

## Tests

1. The shell examples above, on a copy of `examples/first-bounce` (as `crates/strobe-cli/tests/check.rs` does it).
2. A wrong second command leaves the file untouched, byte for byte.
3. The file changes between opening and saving (call the inner function with a hook): both changes are in the file.
4. `look` on a scene with 5,000 keys gives under 60 lines and takes under half a second.
5. `picture` with `11-16` gives a picture 3 frames wide and 2 high. Look at it: the numbers can be read.
6. Every tool refuses an unknown field, and says which are known.
7. `test` on a copy with 30 failing tests: under 60 lines, and `data` has 30. On one that passes: one line.

In the skills (`game-testing` names the tool `test` beside the command): `strobe look` comes before reading a scene file, and show `change` and `picture --frames`.

## Left out

MCP (710), comments, takes, references and models (each adds its own tool later), changing documents (agents edit text files by themselves).

Done when: `cargo test -q -p strobe-cli` and `scripts/test.sh`
