# Arrows between things, and boards for agents
<!-- dangle: depends=270 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Arrows with words say what leads where, and agents get a short description of a board and a skill for it. It carries out "Arrows" and "Kinds" in `docs/design/text-and-boards.md`. Picture: `ui-mockup.html#board`, the yellow arrow "Press Play".

Files: `crates/strobe-player/src/board.rs`; `crates/strobe-core/src/boards.rs`, `editor.rs`, `project.rs` (template list), new `template/.agents/skills/boards/SKILL.md`; `crates/strobe-cli/src/tools.rs`, `src/main.rs`; `src/tools.tsx`, `src/board.tsx`, `src/properties.tsx`, `docs/design/window.md`, new `Arrow.test.tsx`.

## Where an arrow goes

260 made the file part: `{"id":"arrow-1","from":"title","at":"playButton","to":"gameplay","text":"Press Play"}`.

```rust
/// The line of an arrow, in the board's units. None when an end is missing.
pub fn route(scene: &Scene, a: &Arrow) -> Option<Route>
pub struct Route { pub from: P, pub bend: [P; 2], pub to: P, pub middle: P }
```

- It begins at the edge of the frame `from`, or of the shape named `at` in it, on the side that faces the target, and ends at the edge of `to`, 8 view points before it.
- One soft curve (a cubic) that leaves and arrives at right angles to the edges. The handles are 0.4 of the distance, at most 300 units.
- Several arrows between the same two frames spread out along the edge, 24 view points apart, in the order of the file. One back is not on top of one there.
- An arrow to the same frame makes a small loop at its top right corner.
- `at` with a name that is not there: from the frame, and `strobe check` says so.

The line is 2 view points thick at every zoom, `#ffcf3f`, with a filled head of 10. The words stand on its middle in 13 points, on a rounded ground of the page's colour, drawn by the window like the titles (270). Arrows are drawn over the shapes. When one end is out of view it is still drawn; when both are and the line does not cross the view, not.

## Drawing one

- **Arrow** tool, `Shift+L`, beside Line, icon `arrow`. Press on a frame or on a thing in one, drag to another frame. While dragging, what would be the start and the end light up with a yellow edge. Let go on nothing: no arrow.
- When the start is a shape without `name`: it gets one, from the text in it ("Press Play" gives `pressPlay`), or from its clip (`button`, `button2`), in the same undo step.
- Then the field for the words opens on the arrow. Enter or Escape ends it.
- With Move: press an arrow to choose it, drag an end to another frame, Delete removes it, double click changes the words.
- Properties for an arrow, section **Arrow**: Words, From ("Title, playButton") and To, both as menus of the frames.

Commands as in 260; `add_arrow` takes `from`, `at`, `to`, `text`.

## In short, for agents

`strobe board boards/story.board.json` prints what an agent needs before it looks at pictures:

```
Story: 2 shots (2.3 s), 2 screens. The game's screen is 1280 x 720.

shot-1  Shot, 2.0 s    "The ball hangs"
        note: It hangs in the air.
        5 shapes, clips: Ball (ball), text: "Once upon a time"
shot-2  Shot?, 0.3 s   "It hits the ground"
        sound: audio/bounce.wav at 0.1 s
title   Screen         "Title"
        clips: Button (playButton, label "Play"), Button (quitButton, label "Quit")
        playButton -> gameplay: "Press Play"
Not in a frame: text "Is the moon too big?"
"?" is a guess. Correct it with: strobe change … '{"do":"set_board_frame","id":"shot-2","kind":"shot"}'
```

- `--pictures <folder>` writes each frame as `shot-1.png`, 960 wide. `--json` gives the same as data. It is an entry `board` in `TOOLS` (067), so agents have it over MCP (068) too, with the pictures as pictures. `look` on a board gives the same text.
- Order: shots first in their order, then screens, characters, sketches.

**An agent's correction:** `set_board_frame` from the command line keeps `"guess": true` unless `"sure": true` is given, while the window always sets it to certain. So a person can still see what was only an agent's idea. In both cases a kind without `guess` is not changed from the command line: "A person chose Shot for this frame. Ask before changing it."

## The skill: boards/SKILL.md

About 60 lines, in the tone of the other skills in the template:

- When to use it: reading or drawing a storyboard, a game screen, a character sheet.
- First `strobe board`, then the pictures, then `docs/`.
- What each kind means and what comes out of it: a shot becomes a scene; a screen becomes a scene with buttons and code; a character sheet is what clips are drawn after; a sketch is only thinking, never made into something without being asked.
- The rules: frames at real size; things in one place in all shots share an id and a name; never change what a person drew, put your own beside it or in a copy of the frame; notes and arrows are direction and win over the drawing where they differ.
- Draw on the layers Notes, Characters, Things and Background, and give each thing a name. The commands for drawing come with 294, which extends this skill.
- A small board as JSON to copy, with a shot, a screen with a Button clip, and an arrow.
- Drawing does not start by itself: nothing is made into scenes unless someone asked.

Add it to `GUIDES` in `project.rs` and to the table in the template's `AGENTS.md`. Existing projects get it in the way the other guides are renewed; if there is no such way yet, only new projects have it.

## Tests

- `route`: right, left, above and below; same frame; three in parallel; from a shape in a turned group.
- Moving the target frame moves the arrow's end. Deleting it removes the arrow; undo brings both back.
- `strobe board` on the example above gives exactly that text (`crates/strobe-cli/tests/`).
- Guess rules: from the command line with and without `sure`, and on a kind chosen by a person.
- Window (`Arrow.test.tsx`): draw from a button to another frame, write "Press Play", picture; drag the frame, picture; undo.

## Left out

Arrows between loose things on the open page, bends set by hand, trying the screens by pressing their buttons, "Make scenes" (700s).

## When you are done

- Quick check while working: `cargo test -q` and `scripts/hidden.sh nsh test --target linux Arrow.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
