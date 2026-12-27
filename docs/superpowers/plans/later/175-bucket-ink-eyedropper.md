# Paint bucket, ink bottle and eyedropper
<!-- dangle: depends=170 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Colour with a click. It carries out "Paint bucket (G)", "Ink bottle (S)" and "Eyedropper (I)" of the mockup.

Files: `crates/strobe-core/src/editor.rs`, new `bucket.rs`, new `tests/bucket.rs`; `src/studio.ts`, `src/tools.tsx`, `src/stage.tsx`, `src/properties.tsx`, `src/commands.ts`, `src/tabs.ts`, `docs/design/window.md`, new `Bucket.test.tsx`.

## Paint bucket (`Tool::Bucket`, G)

A click does the first of these that fits:

1. **On a shape's fill:** it gets the current fill, colour or gradient. Shapes in groups too, without opening them. For an instance: "Ball is a clip. Open it to colour it."
2. **Inside a closed path without a fill:** it gets one.
3. **In an area that lines close off together,** such as two pencil lines that cross: a new path is made that fills the area, and is put right behind the backmost of the shapes around it.
4. Otherwise nothing happens and the state's `note` says "This area is not closed."

How to find the area for 3, on the current layer and key (or in the open holder):

- Turn every outline and every line into straight pieces, exact to 0.25 view points. Lines count with their width, so the area ends in the **middle** of a line and no gap shows.
- **Gaps:** an open line's end that is within `gap` of another end or line gets a straight bridge to the nearest place. `gap` is in view points: None 0, Small 4, Medium 10, Large 20. At first Small.
- Put all this together as thin closed strips (0.02 wide), join them with one call of `combine` (160), and take the hole that contains the click: the smallest `hole` around it. Holes in it that have shapes of their own stay holes (`rings`).
- Thin the outline and give it handles with the brush's function from 170.
- At most 2,000 shapes near the click; when `combine` fails: the note "This area could not be filled."

Dragging with the bucket colours each shape passed over (1 and 2 only), as one undo step.

## Ink bottle (`Tool::Ink`, S)

A click on a shape gives it the current outline colour and width; on one without an outline adds it. Reach: 6 view points around the outline, or anywhere on the fill. Dragging does several. With the outline colour set to none it removes the outline.

## Eyedropper (`Tool::Pick`, I)

- A click takes fill, outline, width and opacity from the shape under the pointer, looking into groups **and clips** and at settings and tints as they show on this frame. With shapes selected, those get them too.
- With Alt: only the colour at that very place, also from pictures (the pixel) and gradients (the mixed colour there), into the chosen swatch of the colour panel (155). Work it out from the shapes, not from the screen, so it works while zoomed out.
- After a pick the tool goes back to the one before it. `hover` shows a small swatch with the colour beside the pointer.
- Holding I while another tool is chosen picks for the moment only if key up events reach the window; otherwise leave that out.

## Commands for agents

`{"do":"fill_at","x":..,"y":..,"gap":4}` and `{"do":"pick_at","x":..,"y":..,"exact":true}`, in the scene's units; `pick_at` answers in the state's `picked: string | null`. `{"do":"bucket","gap":4}` sets the gap; the window remembers it as it does `show` (132).

## The window

Three tools with the mockup's icons `bucket`, `ink` and `dropper`, and the keys G, S and I. That makes 18 tools of 36 points, and one column holds about 15 in a window 640 high: use a second column when there is no room for one, and take a picture at 1000 by 640. With the bucket, Properties shows "Close gaps": None, Small, Medium, Large. Check that plain S and G do nothing else yet, and that they do not fire while a text field has the focus.

## Tests

- Each of the four cases. A gradient. A shape in a turned, closed group.
- Four pencil lines that cross like #: a click in the middle fills only the middle, with 4 corners, reaching the middle of the lines.
- A gap of 8 view points is closed with Medium and not with Small, at zoom 1 and 4.
- A circle inside a closed square of lines: the filled area has it as a hole when it has its own fill.
- Ink on and off. The eyedropper through a tinted instance gives the tinted colour; on a black to white gradient the middle is grey; on a PNG the pixel.
- One undo for a drag over three shapes.
- Window: two crossing pencil curves, fill the area between, picture; pick its colour, draw with it.

## Left out

Filling over several layers, filling pictures (later step), colours from outside the window.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core` and `scripts/hidden.sh nsh test --target linux Bucket.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
