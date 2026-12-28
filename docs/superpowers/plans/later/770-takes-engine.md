# Takes: results that wait

<!-- dangle: depends=765,720,072 -->

Carries out "Takes" of `docs/design/agents.md`, without the window.

**Goal:** an agent delivers a result as a take; nothing in the project changes until it is kept; a redo keeps hand edits; a take knows when its source has changed.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `crates/strobe-core/src/merge.rs`, `history.rs` (`together`, `back`), `crates/strobe-cli/src/tools.rs`, `docs/design/text-and-boards.md` (`board.frames`).

## Files

New `crates/strobe-core/src/takes.rs` and `tests/takes.rs`; `project.rs`; `crates/strobe-cli/src/tools.rs`, `main.rs`, `mcp.rs`; the template: a new skill `takes`.

## The file

`.strobe/takes/<id>/take.json` and `files/`, as in the design note. The id is made from what it is for and a letter: `story-shot-2-a`, `-b` … `-z`, `-aa`. Fields: `strobe, id, for, stage, title, note, agent, model, made, state, files, sources, references, from, about`; `stage` is `timing`, `final` or left out; `state` is `making`, `waiting`, `kept` or `dropped`. Unknown fields are kept and written back, because other programs write these too.

`for` names a source: a path, or a path and `#` with the id of a frame on a board (`boards/story.board.yaml#shot-2`), a layer or a clip's name.

## Functions

```rust
pub fn list(p: &Project, r#for: Option<&str>) -> Vec<Take>;                 // newest first
pub fn add(p: &Project, new: NewTake, from: &Path) -> Result<Take, String>;  // copies the files in
pub fn keep(p: &Project, id: &str, picks: &HashMap<String, Side>) -> Result<Kept, String>;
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
4. All as one step of the history (`together`). `takes back <id>` puts that step back; then the take waits again.
5. Another kept take `for` the same source becomes `waiting`. Its files that the new one does not have stay, and are named in the answer.

Before writing, run `strobe check`'s test on the take's files as if they were in the project. What is broken is named, and the take is not kept.

**Hand edits and doing it again.** A kept take still has what was delivered. `hand_edits` compares it with the project. `again` gives: the old take, the hand edits in words and as files, the sources as they are now, and what changed in them. When the new take comes (`from` is set) and `keep_mine` is on, `add` puts the hand edits on it at once: `merge` with was: the old delivery, mine: the project now, theirs: the new delivery, preferring mine. Clashes are listed in `about` and shown later; the untouched delivery stays in `delivered/`, so the switch can be turned off.

**Room:** the last 5 dropped takes for each source are kept with their files; of older ones only `take.json`. Kept ones always stay.

## Tools

| Tool | Input |
|---|---|
| `take` | `do`: `begin` with `for`, `stage`, `from`; `finish` with `id`, `title`, `note`, `model`, `references`; `add`: both at once, with `in`, a folder; `again` with `id`: the brief for doing it again, as text |
| `takes` | `do`: `list` with `for`, `state`; `keep`, `drop`, `wake`, `back` with `id`. Each with what changed in its sources |

**Working in a take.** An agent works on the person's own files, so a result that should wait must be made somewhere else, and still find the project's clips and pictures:

```sh
strobe take begin --for boards/story.board.yaml#shot-2          # story-shot-2-b
strobe add scene shot-2 --take story-shot-2-b
strobe change scenes/shot-2.scene.yaml - --take story-shot-2-b
strobe picture scenes/shot-2.scene.yaml --take story-shot-2-b
strobe take finish story-shot-2-b --title "Flat squash, 3 frames"
```

- Every tool with a project gets one more field, `take`. Paths stay as they are in the project. **Reading** looks into the take's `files/` first, then into the project; **writing** goes only into the take. Build it into `Project` (`Project::over(folder)`, used by `resolve`, `read`, `write`, `list`), not into each tool; `Place` gets `take`. Tools that make no sense there (`history`, `notes`, `window`) refuse it.
- An agent that edits files by itself writes into `.strobe/takes/<id>/files/`, with paths as in the project. `begin` prints that folder.
- Until `finish` the state is `making`: it is in no list of the window but as "1 is being made". `finish` checks it as **keep** does and names what is broken. One that was not touched for 7 days is thrown away.
- `keep` and `drop` answer: "Kept. Do this only when the person said so."

`stage`, title and picture for the lists: `pub fn face(take) -> (path, frame)` gives the scene or picture that stands for it: the first scene, its middle frame.

## The skill

`takes` in the template: use one for anything a person should choose or approve (a scene from a shot, art, sound, music); not for small fixes. One result, one take. Say in `title` what is special about it in under 6 words. Look at your own result before you hand it in.

## Tests

1. Add, list, keep, take back, drop, wake.
2. The project's file changed meanwhile elsewhere: both; in the same place: a clash, nothing written.
3. Keep, change the ball's color by hand, do it again with a new squash: the new one has the color and the squash. With the switch off: only the squash.
4. Change shot 2's drawing: its take is old, shot 1's is not. Move shot 2 on the board: not old. Change `docs/art-style.md` that both name: both old, with words.
5. A take with a scene that does not load is not kept, and the sentence names it.
6. Through MCP with `take`: a scene is made, changed and pictured with a clip of the project and one that is only in the take; not one file of the project changes before `keep`.

## Left out

The window (775), jobs for whole boards (780), choosing parts of a take.
