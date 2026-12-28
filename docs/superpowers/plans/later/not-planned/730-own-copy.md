# An agent's own copy, and its change

<!-- dangle: depends=068,720 -->

> **Put aside on 27 December 2026.** Strobe has no chat; people bring their own agent. Why, and when to take this up again: `docs/design/agents-inside.md`. No other plan may wait for this one. Written before 071 to 074 and the new 770: correct it against the code first.

Carries out "An agent's own copy" in `docs/design/agents.md`.

**Goal:** a copy of a project that is kept up to date with it, and a list of what was changed in the copy, which goes into the project as one step that can be undone. Engine and shell only.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `crates/strobe-core/src/merge.rs`, `project.rs`, `crates/strobe-core/src/editor.rs` (stamps, `refresh`).

## Files

New `crates/strobe-core/src/copies.rs`, `change.rs` and `crates/strobe-core/tests/copies.rs`; `project.rs` (a function that walks all files, dotted ones included; and `write_bytes` as plan 600 describes it, if it is not there yet); `crates/strobe-cli/src/main.rs`; `crates/strobe-core/Cargo.toml` with `dirs = "7"` (MIT or Apache-2.0).

## Where

`<data folder>/strobe/work/<project>/<agent>/`, with the user's data folder from `dirs::data_dir()`, or `STROBE_WORK` when it is set (tests set it). `<project>` is the folder's name and 8 letters of a hash of its full path. **Not inside the project:** if the project lies in a Git repository, an agent in a subfolder would take the repository's top folder for its own and change the wrong files.

```
agent.json        id, task, command, session, when made
was.json          every file: path, size, stamp in the project, hash
was/              text and JSON files up to 2 MB as they were, for putting changes together
copy/             the project, where the agent works
```

Left out of a copy: `.git`, `.strobe`, `published`, `node_modules`, `target` and links. Other dotted files go along (`.agents`, `.mcp.json`). `std::fs::copy` shares disk space by itself on file systems that can (btrfs, APFS); on others it costs space, and that is accepted. Use 4 threads. Measure a project of 2,000 files and 1 GB on this machine and write the time in the report.

## Functions

```rust
pub struct Work { /* paths, was */ }
impl Work {
    pub fn start(home: &Project, agent: &str) -> Result<Work, String>;       // makes it, or finds the one there is
    pub fn project(&self) -> &Project;                                       // the copy, to work in
    pub fn freshen(&mut self) -> Result<Vec<Clash>, String>;                 // brings in what the person changed
    pub fn change(&self) -> Result<Change, String>;                          // what the agent changed since
    pub fn drop_change(&mut self) -> Result<(), String>;                     // the copy becomes the project again
    pub fn remove(self) -> Result<(), String>;
}
pub struct Change { pub files: Vec<Changed> }
pub struct Changed { pub path: String, pub kind: String, pub what: What, pub says: Vec<String>, pub clashes: Vec<Clash> }
pub enum What { Added, Changed, Removed, Renamed { from: String } }
pub enum Pick { Merge, Mine, Theirs, TheirsBeside }
```

- **freshen** runs before each message to the agent. For each file the project changed since `was`: unchanged in the copy: take it. Changed in both: `merge` with `prefer: Theirs` (the agent's), and remember the clash for later. Then `was` is the project's state now.
- **change** compares by size and stamp first and by hash only when they differ. `says`: for scenes from `summary::difference` ("frames 12 to 15"), for text the number of lines added and removed. `Renamed` when a removed and an added file have the same hash.
- `change` is called when the agent has stopped. When it is called while it works, files younger than half a second are left for the next time, because they may be half written.

## Keeping it

```rust
pub fn keep(home: &Project, work: &mut Work, picks: &HashMap<String, Pick>) -> Result<Kept, String>;
pub struct Kept { pub id: String, pub files: Vec<String> }
pub fn take_back(home: &Project, id: &str) -> Result<Vec<Clash>, String>;
```

1. Work out every file first: merged, or as picked. If a clash has no pick, change nothing and answer with the list.
2. Write what the files were before into `.strobe/undo/<id>/` (`step.json` and the old files). `.strobe/.gitignore` is made with the line `undo/` if it is not there.
3. Write the files with their stamps. When one changed at that very moment, work that one out again, at most three times. If it still fails, put back what was written and say so.
4. `was` and the copy now equal the project.

`TheirsBeside` writes the agent's version next to yours: `ball-bounce-timing.md`.

`take_back` puts the old files back. If a file was changed since, it is merged (was: what was kept; mine: now; theirs: what it was before), so later work is not lost; clashes are answered, not hidden. The last 50 steps are kept.

An open scene picks the new file up through `Editor::refresh` as one undo step, as with every outside edit. Whoever calls `keep` from the window saves open files first.

## In the shell

```sh
strobe copy start night-shift            # prints the folder
strobe copy change night-shift           # what is different; exit code 1 when nothing is
strobe copy keep night-shift [--mine path] [--theirs path]
strobe copy freshen night-shift
strobe copy remove night-shift
```

So several outside agents can work side by side without Git too. `remove` refuses while there is a change that was neither kept nor dropped, unless `--drop` is given.

## Tests

With `STROBE_WORK` in a temporary folder:

1. Two copies of one project. A changes frame 1, B changes frame 40 of the same scene and a document. Keep A, freshen B, keep B: everything is there.
2. The person edits the document while A works on it, other lines: both. The same line: `keep` answers with the clash and writes nothing; with a pick it does.
3. `take_back` after `keep`: the project is as before, byte for byte, and files that were added are gone.
4. `take_back` after the person changed the same scene elsewhere: only the agent's part goes.
5. A file renamed in the copy comes out as `Renamed`.
6. A project inside a Git repository: `git rev-parse` in the copy fails.
7. `keep` is stopped in the middle (a hook after the first file): afterwards all files are old, or `take_back` makes them so.

## Left out

Starting agents (740), the window (750, 755), copies on other computers.
