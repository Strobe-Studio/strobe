# History: the version before is always there
<!-- dangle: depends=069,547 -->

Read first: `AGENTS.md`, `docs/design/agents.md` ("History"), `docs/design/settings.md`, `crates/strobe-core/src/project.rs` (`list`, `stamp`, `write`), `editor.rs` (`save`, `refresh_scene`), `crates/strobe-cli/src/tools.rs` and `mcp.rs`, where the window looks for changes from outside, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Agents work on the project's own files. Whatever they change or delete, the version before can be put back, also when the whole folder is gone. Engine, shell, MCP, and one message in the window; the page with before and after is plan 755.

Files: new `crates/strobe-core/src/history.rs` and `tests/history.rs`; `project.rs`, `editor.rs`, `settings.rs`; `crates/strobe-cli/src/tools.rs`, `main.rs`, `mcp.rs`, `skill.md` (071, one line if it is there); `ext/strobe-native/src/lib.rs`, `src/studio.ts` and where the window shows messages; the template's `check-your-work`; new `History.test.tsx`.

## Where

`<data folder>/strobe/history/<folder's name>-<8 letters of a hash of its full path>/`, with the user's data folder (`dirs::data_dir()`; look whether `dirs` is there already), or `STROBE_HISTORY` when it is set. `bin/test` sets it to a folder of its own, as it does with `STROBE_STATE`. **Never inside the project.**

```
project.json      the full path, when it was last seen
now.json          every file: path, size, stamp, hash
kept/<hash>       contents, each once, by blake3
steps.jsonl       one step on each line
```

- **What is kept:** all files of the project but `.git`, `published`, `node_modules`, `target`, `.strobe/cache`, and links. A file over 50 MB is listed but not kept, and every answer that names it says so.
- `std::fs::copy` shares disk space by itself where the file system can. First look at a project of 2,000 files and 1 GB: on a thread, never holding up the window. Measure it and write the time in the report.
- **A folder that was moved or renamed:** there is no history for this path, and one exists whose path is gone and whose `now.json` has at least half of its files here with the same hash: that history goes on under the new path.
- Two programs may look at once (window and command): a lock file beside `steps.jsonl`; who does not get it within 2 seconds goes on without looking.

## Functions

```rust
pub struct Step { pub id: String, pub at: String, pub by: By, pub files: Vec<Moved> }
pub enum By { Outside, You, Back { of: String }, Together { what: String } }
pub struct Moved { pub path: String, pub was: Option<String>, pub now: Option<String> }   // hashes; None: there was no file

impl History {
    pub fn open(p: &Project) -> Result<History, String>;
    pub fn look(&mut self) -> Result<Option<Step>, String>;            // what changed since the last look
    pub fn saved(&mut self, path: &str) -> Result<(), String>;         // Strobe wrote this file itself
    pub fn steps(&self, path: Option<&str>) -> Vec<Step>;              // newest first
    pub fn read(&self, hash: &str) -> Result<Vec<u8>, String>;
    pub fn back(&mut self, step: &str, paths: &[String]) -> Result<Step, String>;
    pub fn together(&mut self, what: &str, files: Vec<New>) -> Result<Step, String>;
}
pub struct New { pub path: String, pub text: Option<Vec<u8>>, pub stamp: Option<String> }
```

- **look** compares size and stamp first, and reads a file only when they differ. A file younger than half a second waits for the next look, for it may be half written. Changes from outside within 10 seconds of each other belong to one step, which stays open for at most 10 minutes. A removed and an added file with the same hash are shown as renamed.
- **saved:** what the window saves becomes the present version. It is a step of its own only when this file has had none for 10 minutes, so that typing does not fill the history.
- **back** puts files back as they were *before* that step; without paths all of its files. What is there now is kept first, so a `back` can be taken back, and nothing is asked. A file that did not exist before is removed.
- **together** writes several files as one step. All stamps are looked at first; if one does not fit, nothing is written and it is named. If it is stopped in the middle, the next `open` finds the step begun (it is written first, marked so) and puts the old files back. Takes (770) use this.
- An open scene or document takes a file that was put back like any change from outside.

**Who looks:** the window when it opens a project and then together with its look for outside changes; `tools::call` before every tool that has a project, and after one with `changes`; `strobe mcp` the same way. An error in the history never stops the work: it is said once.

**Room.** Settings, all of them yours: `history.on` (true), `history.days` (30), `history.room` (2, in GB for one project). Older steps go first, at most once a day; the last step and what `now.json` names always stay. `history.on: false` keeps nothing and says so when somebody asks for a step.

## The command

```sh
strobe history                                   # the last 20 steps
strobe history scenes/title.scene.yaml           # only this file's
strobe history show 7k2                          # its files, and what changed in words
strobe history back 7k2                          # everything of this step
strobe history back 7k2 docs/story.md            # one file
strobe history lost                              # projects whose folder is gone
strobe history back --folder /home/me/my-game    # the whole project as it was last seen
```

```
7k2   today 10:02   from outside   3 changed, 1 removed
      scenes/title.scene.yaml, docs/story.md, … 2 more
```

`back` takes `--try`: which files would change, and nothing is written. `show` says for scenes what `summary::difference` (067) says, for texts how many lines came and went. `back --folder` needs a folder that is not there or is empty; else it says so and offers `--into <another folder>`. It is one entry `history` in `TOOLS`, with `do`: `steps`, `show`, `back`, `lost`.

The skills get one line: "Something went wrong with a file? `strobe history <file>` has the versions before. Put back only what you changed yourself, unless the person asks."

## In the window

One message only. When a look finds at least 5 files gone and that is more than a third, or the project's folder itself is gone: "41 files of this project are gone." with **Put them back** and **Leave it**. While the folder is gone, nothing is saved into it piece by piece. Everything else waits for 755.

## Tests

1. A file changed from outside, one removed, one added, one renamed: one step; `back` gives the bytes of before; `back` of that gives the later ones.
2. **The folder is deleted with everything in it, `.git` too:** `lost` names it, `back --folder` brings every file back, compared byte for byte.
3. The files are changed while nothing runs; the next `strobe look` makes the step, and the version before is there.
4. An agent changes a scene through `strobe change` and a document by hand within 3 seconds: one step.
5. The window saves 50 times in a minute: at most one step, and what an outside edit then overwrites is the last saved version.
6. `together` with a stamp that does not fit writes nothing; stopped after the first of three files, the next `open` puts it back.
7. The folder is renamed: the steps are still there. A copy of the project beside it has a history of its own.
8. A file of 60 MB (made with `set_len`): listed, not kept, and said.
9. `days` and `room`: the old ones go, the last stays, and no `kept` file is taken away that a step still names.
10. Two programs at once: 100 commands from two processes, and every line of `steps.jsonl` can be read.
11. A `look` at 2,000 unchanged files takes under 50 ms.
12. The window: remove most files of a copy; the message; Put them back; a picture. Through `bin/hidden`.

## Left out

The page (755), putting two changes together (720), Git, backups on another computer, a name for a version.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test history`.
- Every test above exists and passes. Look at the pictures you made, if there are any.
- Say plainly what you did not test. Do nothing from "Left out".
