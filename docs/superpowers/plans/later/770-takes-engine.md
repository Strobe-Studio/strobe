# Takes: results that wait

<!-- dangle: depends=765 -->

Carries out "Takes" of `docs/design/agents.md`, without the window.

**Goal:** an agent delivers a result as a take; nothing in the project changes until it is kept; a redo keeps hand edits; a take knows when its source has changed.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `crates/strobe-core/src/merge.rs`, `change.rs` (`keep`, `take_back`), `crates/strobe-cli/src/tools.rs`, `docs/design/text-and-boards.md` (`board.frames`).

## Files

New `crates/strobe-core/src/takes.rs` and `tests/takes.rs`; `project.rs`; `crates/strobe-cli/src/tools.rs`; `crates/strobe-agents/src/run.rs`; the template: a new skill `takes`.

## The file

`.strobe/takes/<id>/take.json` and `files/`, as in the design note. The id is made from what it is for and a letter: `story-shot-2-a`, `-b` … `-z`, `-aa`. Fields: `strobe, id, for, stage, title, note, agent, model, made, state, files, sources, references, from, about`; `stage` is `timing`, `final` or left out; `state` is `waiting`, `kept` or `dropped`. Unknown fields are kept and written back, because other programs write these too.

`for` names a source: a path, or a path and `#` with the id of a frame on a board (`boards/story.board.json#shot-2`), a layer or a clip's name.

## Functions

```rust
pub fn list(p: &Project, r#for: Option<&str>) -> Vec<Take>;                 // newest first
pub fn add(p: &Project, new: NewTake, from: &Path) -> Result<Take, String>;  // copies the files in
pub fn keep(p: &Project, id: &str, picks: &HashMap<String, Pick>) -> Result<Kept, String>;
pub fn drop(p: &Project, id: &str) -> Result<(), String>;      // and wake(): waiting again
pub fn hand_edits(p: &Project, id: &str) -> Vec<Changed>;      // since it was kept
pub fn again(p: &Project, id: &str) -> Result<Again, String>;  // what a redo needs
pub fn stale(p: &Project, take: &Take) -> Vec<String>;         // sources that changed, in words
pub fn made_from(p: &Project, path: &str) -> Option<Take>;     // the kept take a file came from
```

**The hash of a source.** For a path: the file's hash. For `#shot-2`: the hash of a tidy text of that frame alone: its own fields but for its place on the board, `guess`, `script` and `made` (292, 294), plus every shape whose middle is on it (in places counted from the frame's corner), plus the files its sounds and clips name. So moving a shot on the board, or changing another shot, does not make it old. Use the board plans' own function for "what is on a frame".

**keep:**

1. A file that did not exist when the take was made and does not now: write it.
2. One that is as it was then: write it.
3. One that changed since: `merge` (was: the file then, which `add` stores under `was/`; mine: now; theirs: the take's). Clashes go back to the caller.
4. All as one step of `change::keep`, so `take_back` works; then the take waits again.
5. Another kept take `for` the same source becomes `waiting`. Its files that the new one does not have stay, and are named in the answer.

Before writing, run `strobe check`'s test on the take's files as if they were in the project. What is broken is named, and the take is not kept.

**Hand edits and doing it again.** A kept take still has what was delivered. `hand_edits` compares it with the project. `again` gives: the old take, the hand edits in words and as files, the sources as they are now, and what changed in them. When the new take comes (`from` is set) and `keep_mine` is on, `add` puts the hand edits on it at once: `merge` with was: the old delivery, mine: the project now, theirs: the new delivery, preferring mine. Clashes are listed in `about` and shown later; the untouched delivery stays in `delivered/`, so the switch can be turned off.

**Room:** the last 5 dropped takes for each source are kept with their files; of older ones only `take.json`. Kept ones always stay.

## Tools

| Tool | Input |
|---|---|
| `take` | `for`, `title`, `files` (paths in the copy), `stage`, `note`, `model`, `references`, `from` |
| `takes` | `for`, `state`; each with what changed in its sources |

For an agent with a copy, `take` takes the files out of the copy, puts the copy back as it was for them, and stores the take in `home`. So they do not turn up again in the agent's change. For an outside agent in the project itself, a file that the project already had is put back the same way from `.strobe`'s knowledge if there is any; otherwise `take` says: write to `/tmp` or any other folder and give `--in <folder>`, where paths are as they would be in the project.

`stage`, title and picture for the lists: `pub fn face(take) -> (path, frame)` gives the scene or picture that stands for it: the first scene, its middle frame.

## The skill

`takes` in the template: use one for anything a person should choose or approve (a scene from a shot, art, sound, music); not for small fixes. One result, one take. Say in `title` what is special about it in under 6 words. Look at your own result before you hand it in.

## Tests

1. Add, list, keep, take back, drop, wake.
2. The project's file changed meanwhile elsewhere: both; in the same place: a clash, nothing written.
3. Keep, change the ball's color by hand, do it again with a new squash: the new one has the color and the squash. With the switch off: only the squash.
4. Change shot 2's drawing: its take is old, shot 1's is not. Move shot 2 on the board: not old. Change `docs/art-style.md` that both name: both old, with words.
5. A take with a scene that does not load is not kept, and the sentence names it.
6. Through MCP with a copy: after `take`, the agent's change is empty.

## Left out

The window (775), jobs for whole boards (780), choosing parts of a take.

Done when: `cargo test -q -p strobe-core -p strobe-cli` and `scripts/test.sh`
