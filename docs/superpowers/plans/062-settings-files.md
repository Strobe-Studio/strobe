# Settings in YAML files, and strobe settings

Read first: `AGENTS.md`, `docs/design/settings.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

The engine reads, checks and changes settings in short YAML files, keeps every comment, and `strobe settings` lists, reads, changes and checks them. This plan does `preferences.yaml` and the machinery for all other files. The window does not use it yet (064).

Files: new `crates/strobe-core/src/yaml.rs`, `src/settings.rs`, `tests/settings.rs`; `Cargo.toml`, `src/lib.rs`; `crates/strobe-cli/src/main.rs`, new `src/settings.rs`, new `tests/settings.rs`; the template's new skill `settings` and its row in `AGENTS.md` (with the copies in `examples/first-bounce`).

## What was tried, and what to use

`yaml-edit` 0.3.6 (Apache-2.0) against a small writer of our own on `saphyr-parser` 0.5.0 (MIT or Apache-2.0, two small dependencies), with 16,896 random changes to random files with comments:

| | `yaml-edit` | our own |
|---|---|---|
| Took broken files as good | yes: `a: b: c`, a line indented wrongly, a tab, a name used twice | no, each with its line |
| Wrote nothing or something else, without a word | 2,654 | 0 |
| Refused with a sentence | 0 | 140 (a value inside `{ }` that was no section) |
| Comments, order, unknown names kept | yes | yes |

**Use our own writer.** `saphyr-parser = "=0.5.0"` in `strobe-core` only; it gives events with the place of each in the text. Keep `serde_json`'s `Value` as the form of all values, with the feature `preserve_order` (look whether scenes still save the same).

## yaml.rs

```rust
pub struct Wrong { pub line: usize, pub says: String }
pub fn read(text: &str) -> Result<Value, Wrong>;                       // an empty file is an empty object
pub fn line(text: &str, path: &[&str]) -> Option<usize>;               // the line a name stands on; "3" is also the fourth entry of a list
pub fn set(text: &str, path: &[&str], new: Option<&Value>) -> Result<String, Wrong>;  // None takes it out
pub fn text(value: &Value) -> String;                                  // a whole new file, block form
```

**Reading.** Turn the events into a tree in which each value knows its bytes, its line and whether it is in flow form (`{ }`, `[ ]`). The parser counts **characters**, not bytes: make a table first. Unquoted words: `true`, `false`; `null`, `~` and nothing are null; `-?(0|[1-9][0-9]*)(\.[0-9]+)?` is a number; everything else is text (so `no`, `010`, `1e3`, `0x1F`, `12:30` are text). Mistakes: anchors, aliases, tags, a second document, a name used twice.

**Also for files that are work** (maps, songs, text styles; `docs/design/settings.md`, "YAML files that are part of the work"). They come with later plans, but the reader and writer are made for them now:

- `pub fn read_words(text) -> Result<Value, Wrong>`: like `read`, but every unquoted name and value is text as it is written: `off`, `1`, `050`, `null`.
- `|` and `|-` blocks are read as text with line breaks. `text` and `set` write a text with line breaks that way.
- `pub fn set_all(text, changes: &[(Vec<String>, Option<Value>)])`: many changes, with the reading again and comparing done once at the end.
- Limits against strange files: 8 MB, 64 levels deep. An answer, never a panic.

**Changing** touches only the bytes of one value:

- The name is there with a value on one line: replace those bytes. With a list or section over several lines: from after the colon to the end of the value. With nothing after the colon: put it there.
- Not there: go down as far as the file goes. In a section in block form, add lines after its last entry, indented like its first; at the top level, at the end of the file. In flow form, add `, name: value` before the bracket. Where nothing stands after a name, add lines under it. Where a plain value stands in the way, say so.
- Take out: the lines of the entry. A section that would be left empty goes too, but comments of the lines around stay.
- Keep the file's line ends (`\r\n`) and add a missing one at the end first.
- **Then read the result and compare it with what was meant.** Not the same: an error, and nothing is written. This check caught every mistake the trial's writer made.

**Writing a word:** in block form a value may hold commas, brackets that do not come first, and a `:` with no space after it without quotes, and a name may be `1-2` or `1,3` (songs are full of these); inside `{ }` and `[ ]` the stricter list holds. In double quotes (JSON's way, which YAML reads) when it is empty; begins or ends with a space; begins with a digit, `+`, `-`, `.` or one of `! & * ? | > @ % ' " # = : ~` or a back quote; has `: `, ` #`, a bracket, a brace, a comma or a control character; ends with `:`; is `<<`; or is one of true, false, null, none, yes, no, on, off, y, n, nan, .inf in any capitals. Else plain. Lists of single values on one line: `[a, "1.10"]`.

## settings.rs

```rust
pub enum File { Preferences, Grids, Layouts, Shortcuts, Agents, Models, Keys, Project }
pub enum Place { Mine, Project, Both }
pub enum Kind { YesNo, Number { min: f64, max: f64, whole: bool }, Words, Color { none: bool }, Choice(&'static [&'static str]), Size { min: f64, max: f64 } }
pub struct Setting { pub name: &'static str, pub about: &'static str, pub kind: Kind, pub default: &'static str, pub place: Place, pub part: &'static str }
pub const SETTINGS: &[Setting];
pub struct Home { pub config: PathBuf, pub state: PathBuf }            // Home::here(): from the environment
pub struct Got { pub name: String, pub value: Value, pub from: From, pub file: Option<PathBuf>, pub line: Option<usize>, pub changed: bool }
impl Settings {
    pub fn open(home: &Home, project: Option<&Project>) -> Settings;   // never fails
    pub fn look(&mut self) -> bool;                                    // reads again what changed; true when a value is another
    pub fn get(&self, name: &str) -> Result<Got, String>;
    pub fn all(&self) -> Vec<Got>;
    pub fn set(&mut self, name: &str, value: Option<Value>, place: Place) -> Result<(), String>;
    pub fn wrong(&self) -> Vec<Finding>;
    pub fn explained(&self, file: File) -> String;
}
```

- `SETTINGS` holds the 14 of the table "Now" in `settings.md` that are not only the project's. `default` is YAML text; a test reads each and checks it against its kind. A name may have `*` for a free name (`layouts.*.width`); none is there yet, but `get`, `set` and the checks know it, and a test proves it with a list of its own (`Settings::with(list, …)`).
- `part` is the part of the Preferences page: General, Look, Stage and grids, Layouts, Shortcuts, Agents, Models, Export.
- The project's file is `strobe.yaml`. It is read when it is there; 063 makes it. `set` for the project without that file: "This project has no strobe.yaml yet."
- **A file is taken when its stamp is the same twice, 100 ms apart.** `look` never waits: it notes the stamp and takes the file at the next call that is at least 100 ms later. `open` does wait, for a file younger than 100 ms. Measured with a program that empties and refills a file: about 1 in 100 reads saw half a file, and one of 1,556 had the same stamp before and after.
- Broken files, single wrong values and unknown names behave as "How the files behave" says. Sentences name file, line, value and what is allowed.
- `explained`: the whole file as it would be with every default, each under a comment with its `about` and what is allowed. It reads back without a mistake.

**Writing:** take the lock (`File::lock` of the standard library, on `.lock` in the config folder; for a project a file in the state folder named like the project's), read, change, write a temporary file beside it, `sync_all`, look at the stamp once more, rename. Another stamp: begin again, five times at most. Follow a link to the real file first, so the link stays. Keep the file's rights; `keys.yaml` is made with 0600. `Project::write` has the same way of writing: share it.

Measured: two programs changing one file 300 times each lost 111 changes without the lock and none with it, 0.1 ms a change. An editor that knows no lock lost none of 100.

## The command

```sh
strobe settings                         # what is not the default, and where it is written
strobe settings list drawing            # all whose name or explanation has the word
strobe settings get drawing.width
strobe settings set drawing.width 6             # --here: for this project
strobe settings unset drawing.width             # back to the default, or to yours with --here
strobe settings check                   # every mistake; exit code 1 when there is one
strobe settings example preferences     # the whole file with explanations
strobe settings files                   # where each file lies, and whether it is there
```

`--json` on each. The value is read as YAML, so `[1920, 1080]` and `none` work. Outside a project everything but `--here` works. `strobe check` tells the mistakes in the project's own file as findings; yours are not its business.

## The skill

`template/.agents/skills/settings/SKILL.md`, at most 60 lines: which file holds what, `strobe settings list` before guessing a name, change with the command (it keeps the comments and checks), `check` after an edit by hand, quotes for `"#…"`, `"1.10"` and words with `: `, never ask for a key or write one into a project. Its YAML examples are read by a test.

## Tests

- **Changing:** the eight cases above, each against a kept text. `\r\n`, a missing line end, a file of comments only, letters such as é before the place. Then 5,000 random files and changes with a fixed seed: never something else than meant, every line outside the entry the same.
- **For work files:** `read_words` with `off`, `no`, `1`, `1-2: A4 1/4, r 1/8`; a `|` block of rows such as `t.......`, read, changed and written; 40 changes with `set_all` in a file of 2 MB under a second in a release build; 5,000 broken texts without a panic; a JSON text gives the same value as `serde_json`.
- **Traps:** each word named above is written and read back as the same text, also in a list. Broken files: the four that `yaml-edit` let pass, the marks of a merge that went wrong, an unclosed quote: an error with the right line.
- Order: default, mine, project; one wrong value beside a good one; a broken file after a good one, then mended; a broken file is not written.
- Two threads with 200 changes each to one file, none lost. A link stays a link.
- `cargo tree -p strobe-player -p strobe-gpu -p strobe-sound -e normal` names no `saphyr` and no `strobe-core`: a test that runs cargo, and holds for every crate that ships in games.
- The command: each line above, with `STROBE_CONFIG` in a temporary folder. `bin/test` sets `STROBE_CONFIG` and `STROBE_STATE` to folders in its `$work` before anything runs, so no test ever reads or writes the person's own files; say so in `AGENTS.md` under "Commands".

## Left out

`strobe.yaml` and old projects (063), the window (064), the page (065), agents, models and keys (066).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core -p strobe-cli --test settings`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
