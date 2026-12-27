# In-between frames drawn by a model

<!-- dangle: depends=820 -->

> **Find out first, and stop if it fails.** Take six pairs of drawings: a ball, a turning head, a waving hand, a walk, hair in the wind, a pixel figure; flat colors, clean outlines, 24 frames a second, 3 to 7 frames between. Run them through what is free today: ToonCrafter (Apache-2.0, quiet since early 2025), a video model with first and last picture (Wan 2.2, Apache-2.0, or what has followed it), and RIFE (MIT) for small movements. Put the results in rows beside a plain tween. Judge three things: do the colors stay flat, do the outlines stay clean, do the two key drawings stay exactly as they are? **If fewer than three of six are better than the tween or than drawing by hand, write that down in the report with the pictures, move the plan's rest to "not now", and change nothing in the app.**

Carries out "In-between frames drawn by AI" of `docs/design/directed-animation.md`.

**Goal:** choose two drawn frames, say what happens between them, and get drawn frames back as a take beside the plain tween.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/directed-animation.md`, `docs/design/agents.md` (Takes, Models), `crates/strobe-core/src/slots.rs` (`between`), `takes.rs`, `src/takes.tsx`.

## Files

New `crates/strobe-core/src/between.rs`, `tests/between.rs`; `crates/strobe-cli/src/tools.rs`; `src/timeline.tsx`, new `src/between.tsx`; the template's `making-with-models` skill; a page of advice from your experiment in that skill.

## What goes in

1. The two keys of one layer that are next to each other. Only that layer is drawn, at the scene's size, on a ground of one plain color that the drawing does not contain (tried in this order: `#00ff00`, `#ff00ff`, `#0000ff`; the one farthest from any color in it), because most models know no see-through.
2. Cut to the box around both drawings with a tenth of room, scaled so that its longer side is what the slot wants (a field `side` on the slot, 1024).
3. `frames`: how many between the keys. When a model gives a fixed number, ask for its number and pick the nearest in time.
4. The note, and the easing of the key as words ("slow at the start").

## What comes back is made clean

In this order, each a function of its own with a test:

1. Back to the scene's size and place.
2. **The ground away:** see-through where the color is near the ground's; at edges work out how much of the ground is mixed in and take it out, so that no green rim stays.
3. **Colors back:** each pixel goes to the nearest color of the two key drawings (compared in OKLab) if it is within a small distance; edges between two colors keep their soft pixels. Off by a switch, for drawings with gradients.
4. **The ends agree:** the first and last frames that come back are compared with the keys. If they differ by more than a little, the title of the take says "Does not quite meet the drawings".
5. For pixel art: to the drawing's own grid, and to its palette without soft pixels.

## The take

A new layer over the old one, named `<layer>, drawn`, with one key for each frame holding a `pixels` shape, and a sheet `library/<scene>-<layer>-between.png` with its frames (plan 680: `cell`). The old layer stays and is hidden for these frames only: it gets an empty key at the first in-between, and its next key stays as it was. The two key drawings are never changed.

The takes page shows, beside the take: the plain tween, always, as **Tween**. Often that one wins, and the page must make it easy to see.

## In the window

Right press on a tween's block: **Draw the frames between…**: how many (every frame, every second, or a number), a note, Clean colors (on). After keeping: the frames are ordinary frames; each can be painted over (600 to 670), removed or redone: right press on one or several, **Draw these again**, with the frames before and after as the ends.

**Trace** turns the drawn frames into vector shapes if the drawing had at most 12 flat colors: only if a fitting crate exists (`vtracer` is MIT; look at it) and the result is clean at first sight on your six. Else leave it out and say so.

For agents: `strobe make between scenes/x.scene.json --layer layer-2 --from 12 --to 20 --note "…"`.

## Tests

With a small program as the slot that gives known pictures:

1. Place and size come back to within one pixel.
2. The ground away from a red disc with soft edges on green: no pixel is greener than the disc.
3. Colors back: a disc with noise becomes flat, its edge stays soft.
4. The take kept: frames 13 to 19 show the new ones, 12 and 20 are byte for byte the old.
5. Two of the frames drawn again.
6. The window with `scripts/hidden.sh`, and your six pairs again through the whole way with the best model. Pictures in the report.

## Left out

Training a model on a project's style, drawing keys by a model (`image`), sound.

Done when: `scripts/test.sh`
