# The project's own brushes
<!-- dangle: depends=172 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Make a brush of your own, keep it with the project, and change every line that uses it by changing the brush. It carries out "Own brushes" in `docs/design/lines.md`.

Files: `crates/strobe-player/src/format.rs`, `line.rs`, `art.rs` (`Library`); `crates/strobe-core/src/project.rs`, new `brushes.rs`, `check.rs`, new `tests/brushes.rs`; `ext/strobe-native/src/lib.rs`, `src/studio.ts`, new `src/brushes.tsx`, `src/line.tsx`, new `Brushes.test.tsx`; the template's `project-layout` and `drawing` skills.

## The file

`brushes/Rough ink.brush.json`:

```json
{"strobe":1,"name":"Rough ink","like":"ink","size":14,
 "rough":0.05,"wave":4,"uneven":0.2,"passes":1,"see":1,"nib":[0.4,30],
 "cap":"round","join":"round","dash":[],"widths":[[0,0],[20,100],[100,10]]}
```

- The numbers of `Look` (156). `like` names one of the six styles, and gives what is left out. `size` is only what the brush tool takes when the brush is chosen; a line has its own `width`.
- Limits: `rough` and `uneven` 0 to 1, `wave` 0.2 to 50, `passes` 1 to 4, `see` 0.05 to 1, `nib` 0 to 1 and -90 to 90. Unknown fields are an error.
- No pictures. A brush made from pictures comes with the pixel tools and will be another `like`.
- A line names it: `"line":{"style":"brushes/Rough ink.brush.json"}`. What the line sets itself (its graph, dashes, ends) goes before the brush's.

**Reading:** the player's `Library` gets `brushes`, filled in the same way as clips, so scenes, clips in clips, boards, renders, played games and code get them without more work. A file that is missing or wrong: the line is drawn solid, and `strobe check` says "The brush brushes/Rough ink.brush.json is not there. shape-3 is drawn as a plain line." Meshes kept by the painter must have the brush's stamp in their key.

**Renaming and deleting** go the way of clips in the Library (100): a rename changes all lines that name it; before deleting, "12 lines use this brush. They become plain lines." with **Keep the look**, which writes the numbers into each line as far as `line` has them.

**Publishing:** plan 410 collects what scenes name; brushes are in its list. `brushes/widths.json` (167) is only for the editor and never goes into a game.

## In the window

- The menu of styles (157) shows the project's brushes below the six, each drawn, and **New brush…**, **Edit brush…**.
- **New brush** starts from the present line's look. It asks for a name.
- The editor (`src/brushes.tsx`) opens in Properties in place of the section Line, with **Done**: a drawn sample at the top (an S curve, a straight line and a corner, 100 points high); Like; Roughness, Wobble length, Unevenness, Passes, See-through; Nib flatness and angle (a small ring to turn); Ends, Corners, Dashes; the graph of 167 for its widths. Every change shows at once on all lines in the open scene that use it: "12 lines use this brush."
- Undo works in the brush's own list, as for text styles (245). Saving with the stamp; a change from outside shows at once.
- `brushes/` in the Files list has the brush icon; a press on a file chooses that brush and the Brush tool. The Library shows brushes in a group of their own.

## For agents

In `project-layout`: the folder and the example. In `drawing`: "Use the project's brushes when there are some. Do not make a new one for one line." Tool `look` on a brush file says its numbers and how many lines use it.

## Tests

- Round trip; limits; missing brush; a brush that changes changes the meshes of lines in a scene, in a clip in it and on a board (if boards are there).
- Two lines with one brush and different widths and graphs; what the line sets wins.
- Tween from `solid` to an own brush: exact at both ends.
- Rename and delete with uses in two scenes and a clip; Keep the look gives the same picture for a brush whose numbers `line` can hold, and says which it cannot.
- `strobe render` of a scene with a brush is the same on two runs.
- Window: two strokes, New brush from one, use it on both, change Roughness and the nib, picture before and after; undo.

## Left out

Brushes made from pictures, sharing brushes between projects (copy the file), tilt.

## When you are done

- Quick check while working: `cargo test -q brush` and `scripts/hidden.sh nsh test --target linux Brushes.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
