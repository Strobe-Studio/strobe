# Make scenes from a board

<!-- dangle: depends=775 -->

Carries out "Scenes from a board" of `docs/design/agents.md`.

**Goal:** press **Make scenes** on a board and hand one sentence to your agent. It first makes the rough timing of all shots, then, after approval, one shot in final art, then the rest. Strobe starts no agent.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `docs/design/text-and-boards.md` (Boards), `crates/strobe-core/src/takes.rs`, `src/hand-over.tsx` (073), the template's skills `scenes`, `drawing`, `takes`.

## The job

`.strobe/jobs/<board>.json`:

```json
{ "strobe": 1, "board": "boards/story.board.yaml", "step": "timing",
  "first": "shot-2", "note": "Keep it silly.",
  "shots": {
    "shot-1": { "scene": "scenes/story-1.scene.yaml", "timing": "story-shot-1-a", "timingOk": true, "final": null },
    "shot-2": { "scene": "scenes/story-2.scene.yaml", "timing": "story-shot-2-a", "timingOk": true, "final": "story-shot-2-b" } } }
```

`step`: `timing`, `first`, `rest`, `done`. New `crates/strobe-core/src/jobs.rs` decides everything; the agent only asks what is next:

```rust
pub fn start(p: &Project, board: &str, shots: &[String], first: &str, note: &str) -> Result<Job, String>;
pub fn next(p: &Project, board: &str) -> Next;       // Make { shot, stage, brief } | Wait(why) | Done
pub fn approve(p: &Project, board: &str, step: Step) -> Result<Job, String>;
pub fn refresh(p: &Project, job: &mut Job);          // shots added, removed or changed on the board
```

- Only frames of the kind `shot` count, in the board's order. A guessed kind counts as well; the start page shows it so that it can be corrected.
- Scenes are named after the shot, `scenes/<board>-<n>-<name>.scene.yaml`; a name once given stays when shots are moved.
- **timing:** one take for each shot (`stage: "timing"`). `Wait("The timing waits for you.")` until `approve`.
- **first:** one take of `first` (`stage: "final"`). When the person keeps it, the step is `rest`; keeping is the approval.
- **rest:** the others in order. The next does not wait for a decision on the last.
- A shot whose drawing is marked Final (plan 185): the brief says that the drawing is used as it is.
- A shot that changed on the board after its timing: only that one goes back.

## The brief

What `next` gives with `Make`, as text of under 80 lines plus pictures: the shot's picture at 1280 wide; its note, its passage of the script when it has one (292), length in seconds and frames, sounds, what is around it (the last frame of the one before, the first of the one after); the clips in the library that carry a name found in the shot or its note; the art style document's path; the references that apply (785 adds them); the kept first shot as the example; what the person said about earlier takes of this shot; and the rules of the stage:

**Timing:** grey shapes only, right lengths, right places and camera, sounds in place, no details. Length equals the shot's seconds to the frame.
**Final:** keep the timing's keys unless told otherwise; use clips from the library before drawing new ones; a new figure becomes a clip; colors from the art style.

Tool `job {board, do: "next" | "approve"}` in `tools.rs`; the shell form is `strobe job boards/story.board.yaml next`. Any agent can do the job, and another can go on with it. `Wait` says: "Tell the person, and stop." `approve` is the person's part: its answer and the skill `takes` say to use it only when the person said so in the talk.

`next` with `Make` begins the take by itself (`take begin`, 770) and gives its id, so that the agent works in it from the first command. Asked twice, it gives the same shot and the same take again.

After each take the program itself checks it: the scene loads, its length is the shot's, its size is the project's. A miss goes back to the agent as the tool's answer, and the take is not stored.

## In the window

- **Make scenes** at the top right of a board: a small page: which shots (all ticked, small pictures, their kinds), which first (the longest note is suggested), a note. **Start with the timing** writes the job and shows **Give this to your agent** (073): "In /home/me/my-film, run `strobe job boards/story.board.yaml next` and do what it says. Go on until it says that it waits or is done."
- On the board while a job runs, a thin line on top with its three steps: **Timing 3 of 8**, **First shot**, **The rest**, the present one in the accent color; at the right what waits for the person, as a button. Under each shot a small sign: grey bar (timing), picture (final waits), green tick (kept).
- **Watch the timing** plays all timing takes as one film in the page from 775, with the names of shots along the time bar. **Approve**, or a field "What should change?" that names the shot under the playhead.
- After **Approve**, and whenever something is to be made and no take was touched for 2 minutes, the line on top has the same plate behind **Give this to your agent**. **Stop** ends the job; its takes stay.

Kept scenes play one after another by the project's own means (`goto` of the 500s). Add at the end of the job **Join them**: a scene `scenes/<board>.scene.yaml` with each as a clip after the other, if scenes can be placed as clips by then; else leave it out and say so.

## Tests

1. `jobs.rs` as a table: every step, a shot added in `rest`, one removed, one changed after its timing, the first one dropped twice.
2. A script of `strobe` commands, in place of an agent, does a job of three shots on the example's board from start to end; the approvals come from the test.
3. A timing take of the wrong length is refused, with the right length in the sentence.
4. The window: start, approve, keep, go on after closing and opening the project. Pictures of the board in each step with `bin/hidden`.
5. By hand with a real agent, if one is there: two shots of the example. Put the pictures in the report and say honestly how good they are.

## Left out

Making the board itself from a script (782), screens as game screens, characters from character sheets (880), several agents sharing one job.
