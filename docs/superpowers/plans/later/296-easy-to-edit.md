# Check that a drawing is easy to edit
<!-- dangle: depends=294 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`strobe check` measures whether a person can work with what an agent drew: too many points, shapes without names, loose copies, flat pictures. Agents must fix what it finds. It carries out the last part of "Drawn so that you can edit it" in `docs/design/script-to-boards.md`.

Files: new `crates/strobe-core/src/easy.rs`, `check.rs`, new `tests/easy.rs`; `crates/strobe-cli/src/main.rs`, `tools.rs`; the template's `check-your-work`, `drawing` and `boards` skills.

## What is looked at

- **Always:** things an agent put on boards, known by `made` (294) with a hash that still fits, and the clips they use when an agent's command made them and they are marked rough.
- **With `strobe check --easy [file]`:** everything in that file, or in all scenes, clips and boards.
- What a person drew is never nagged about by itself. Files brought in from old films neither.

## The findings

```rust
pub fn look(project: &Project, scene: &Scene, only: Option<&HashSet<String>>) -> Vec<Finding>
```

| Finding | When | Says |
|---|---|---|
| Too many points | a path has over 60, handles not counted | "shot-2, robot, body has 214 points. Draw it with fewer, or use handles." |
| Traced | over 3 paths in one frame with over 60, or over 1,500 points in one frame | "shot-2 looks traced: 2,310 points. Draw it with simple shapes." |
| No name | a top shape or a group without `name`, or named like its id or kind ("shape-7", "group") | "shot-1 has 3 shapes without a name: shape-7, shape-8, shape-12." |
| Loose copies | two groups with 3 shapes or more, or two paths with 6 points or more, equal apart from place, size, turn and color, in one file | "shot-1 and shot-4 have the same drawing, robot. Make it a clip and use it twice." |
| Flat picture | a picture or SVG drawing that covers over 60 % of a frame, or whose name is the only thing in it | "shot-3 is one flat picture. Draw it with shapes." |
| Loose parts | over 25 top shapes in a frame | "shot-5 has 61 loose shapes. Group what belongs together." |
| Filled line | a filled path without outline that is long and thin: 4 times its area is under 6 % of its outline's length squared, and over 12 points | "shot-2, tail is a line drawn as a shape. Use a line with a width." |
| Wrong layer | a layer that is none of the four and holds agent's things; a figure clip not on Characters | "shot-1: boy is on Background. Put it on Characters." |
| Foreign color | a color that is in no code (#rgb or #rrggbb) in `docs/art-style.md`, when that names 3 colors or more | "shot-2 uses #3b82f6, which is not in docs/art-style.md." |
| Words as shapes | none by measuring; the skill says it | |

- Equal drawing: bring points into the shape's box, round to 1/200, compare kinds, points and order. A hash of that finds copies in one pass, also in a board of 200 frames.
- Loose copies inside one group (two eyes, four wheels) count only from 3 shapes a copy on.
- One finding for each kind and frame, with up to 5 names, so a bad board gives a page and not a book.
- Numbers stand in one place at the top of `easy.rs`, each with a comment. A stroke of the brush has 3 to 23 points (170's trial), so 60 does not hit honest drawing. They are guesses otherwise: run the check on the boards from 294's tests, on `examples/` with `--easy`, and on a drawing made badly on purpose, and correct them. Write what you found in the report.

## How it is told

Findings of this kind have `easy: true`, stand under their own heading "Hard to edit" and count for the exit code of `strobe check`, so an agent's work is not done while there are any. In the window's footer they count like others. `{"do":"draw"}` through the tool `change` answers with the findings of the frame it just touched, at most 5 lines, so an agent sees them at once.

A person can say **It is fine**: `strobe check --fine boards/story.board.json#shot-2` takes the entries out of `made`; from then on the drawing is the person's.

It must stay cheap: the check runs in the background every few seconds. A board of 200 frames with 20 shapes under 30 ms in a release build.

## The skills

`check-your-work`: "Hard to edit" findings are yours to fix, not to explain. Fix the drawing, do not only rename. `drawing`: the limits in one table. `boards`: its last step.

## Tests

- One board for each finding that has it, one that just misses it, and the exact words.
- A person's drawing with 500 points on the same board: nothing without `--easy`, found with it. After a person moved an agent's shape: nothing.
- The six-shot board of 294's tests is clean. If not, correct the drawing commands first and the numbers second.
- `--fine`; exit codes; the time.

## Left out

Mending drawings by machine, judging whether a drawing is good.

## When you are done

- Quick check while working: `cargo test -q easy`.
- Every new test above exists and passes, and you have looked at the pictures made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
