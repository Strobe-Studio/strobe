# A character from a sheet: parts with joints

<!-- dangle: depends=860 -->

> **Find out first, by hand, before any code.** Take three approved figures (front, side, one with a long coat) and get parts out of each in three ways: (a) an agent redraws the figure as vector groups from the picture; (b) a model that takes a drawing apart into whole layers, such as See-through (Apache-2.0, 2026) or Qwen-Image-Layered (Apache-2.0); (c) the `cutout` slot with names, and an `image` slot to fill what was hidden. Turn the upper arm by 60 degrees in each. Judge: is there a hole, does the shoulder look whole, is it still the same character? Build the way that wins as the one offered first. Way (a) is expected to win for the Flash look and needs no model; if so, leave (b) and (c) out and say so.

Carries out "Characters from a sheet" of `docs/design/directed-animation.md`.

**Goal:** one approved drawing becomes a clip with named parts that turn at their joints, checked in three poses before it is accepted.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/directed-animation.md`, `.agents/skills/scene-format/SKILL.md`, plan 030's and 070's code (groups, `pivot`, `name`, `place`), `docs/design/text-and-boards.md` (`character` frames), `crates/strobe-core/src/takes.rs`.

## What a figure is

**No new kind of thing in the format.** A clip with one group for each part, inside each other:

```json
{"id":"arm-left","kind":"group","name":"arm-left","x":300,"y":210,"w":70,"h":190,"pivot":[0.5,0.08],"inside":[
  {"id":"arm-left-shape","kind":"path", …},
  {"id":"hand-left","kind":"group","name":"hand-left","pivot":[0.5,0.1], …}]}
```

- The group's `pivot` is the joint. Turning the upper arm takes along what is inside.
- Names: `body, head, hair, face, eye-left, eye-right, mouth, arm-left, forearm-left, hand-left, leg-left, shin-left, foot-left` and the same with `right` (the figure's own left and right); others are allowed. `mouth` is a mouth clip (820).
- **Depth:** a group draws all it holds at one depth. So the far arm and the near arm are separate chains, one behind the body and one in front of it. Do not split further than that.
- Several views (front, side, back) are frames of one clip with labels `front`, `side`, `back`; the same names in each.
- **Overlap:** each part goes on under its neighbour, round around the joint, by at least half of the limb's width. This is what makes joints look whole.

## Files

New `crates/strobe-core/src/figure.rs` and `tests/figure.rs`; `crates/strobe-cli/src/tools.rs`; `src/figure.tsx`, the board page; the template: a new skill `characters`; `examples/first-bounce/library/` gets one small figure made by hand, as the example for agents.

## Checking a figure

`strobe figure look library/Hero.clip.yaml`: the parts as a tree with joints, which usual names are missing, and what is wrong:

- a joint outside its part's box, or farther than a tenth of its size from what it is joined to;
- **a hole:** turn each part from -45 to 45 degrees in five steps and compare. Pixels near the joint (within the limb's width) that were covered in the rest pose and are see-through now are a hole: "arm-left leaves a gap at 30 degrees";
- the rest pose differs from the drawing it was made from by more than 3% of the figure's pixels, when it has a source. Shown as a picture with differences in red.

`strobe figure poses library/Hero.clip.yaml --out poses.png`: three test poses beside the drawing: **Wave** (one arm up, head tilted), **Walk** (legs and arms apart), **Sit** (hips and knees at 90 degrees). They are tables of turns by name in `figure.rs`; missing parts are skipped.

## In the window

- On a board, right press on a frame of the kind `character`: **Make it a figure…**: which views, a note, and **Give this to your agent** (073). The result is a take; its page (775) shows the drawing, the three poses and what `look` found.
- A clip with at least `body` and `head` gets the section **Figure** in Properties: the tree of parts, a press selects the part on the stage; **Show joints** draws dots at the joints and lines between them. Dragging a joint is the drag of `pivot` that exists.
- With joints shown, dragging a part turns it around its joint and does not move it. The scene's keys and tweens do the rest: a turn between two keys goes the short way.
- **Poses:** **Keep as a pose** writes the turns of all parts to `library/Hero.poses.json`; a press on one sets a key with it at this frame. The three test poses are there from the beginning.

## The skill

`characters`: from an approved drawing to a figure. In this order: look at the drawing; list the parts and what covers what; draw each part whole, round at the joint; place it; `figure look`; `figure poses` and look at the picture; mend; hand in as a take. Colors only from the drawing. When the drawing is marked Final, its lines are kept as they are and only what was hidden is added. With the small example figure.

## Tests

1. The example figure: `look` finds nothing. With the arm cut off straight at the joint: finds the gap. With a joint moved away: finds it.
2. The poses' picture; look at it.
3. A pose kept and set again gives the same turns; `undo` takes it back.
4. Dragging the hand's group with joints shown turns only the hand; dragging the upper arm takes the hand along.
5. The window: from a board's frame to a take made by a script of commands; pictures with `bin/hidden`.
6. Your three figures, made the way that won: pictures of the poses in the report, with an honest judgement.

## Left out

Bending shapes smoothly at a joint, dragging a hand so that the arm follows (inverse movement), making a walk by itself, 3D.
