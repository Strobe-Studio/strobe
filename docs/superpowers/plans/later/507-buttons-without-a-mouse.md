# Buttons without a mouse, and checks for actions
<!-- dangle: depends=490 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also plan 505 (perhaps in `done/`) and `crates/strobe-game/src/buttons.rs`.

## Goal

What 505 left out: Tab, arrow keys and a gamepad's cross choose and press buttons, a screen reader can list them, and `strobe check` looks at actions.

Files: `crates/strobe-game/src/buttons.rs`, `src/world.rs`, `tests/buttons.rs`; `crates/strobe-core/src/check.rs`; `ext/strobe-native/src/game.rs`; the template's `scenes` skill.

## Choosing

**Without a mouse:** `chosen: Option<Id>`. Tab and Shift+Tab go through the reacting nodes in the order they are drawn. Enter, Space or `a` presses the chosen one: `down` while held, `Press` when let go. Arrow keys, the cross and the left stick choose the nearest one in that direction only while a menu is open, or when something is chosen already by Tab; in a menu the first is chosen from the start, but shows `over` only once a key or gamepad was used. Moving the mouse ends choosing. `World::uses(&Input) -> bool` tells whether such a key was used up, so that 535 does not hand it to the game as well.

A chosen button shows `over`, as one under the mouse does. `keys.hit` (535) must not tell what `uses` says was used up.

## Screen readers

`World::buttons(&self) -> Vec<{ id, says, off, x, y, w, h }>` for screen readers: `says`, else the value of a text setting `label`, else the instance's name, else the clip's name.

## Checks

`strobe check`: a `goto` that is neither label nor scene, or both ("goto "end" in scenes/main.scene.json is a label here and also a scene. The label wins."); a `play` label or sound that does not exist; a clip with `over` or `down` but no `up`.

## Tests

- Tab, Shift+Tab, Enter, and the cross in a menu of 2 by 2 buttons. `down` while held. Moving the mouse ends choosing.
- An arrow key in a menu is used up, the same key without a menu is not.
- `buttons`: each of the four places a name can come from.
- Each check, and none for a good project.

## Left out

Reading a real gamepad (537), fields in the window (555).

## When you are done

- Quick check while working: `cargo test -q -p strobe-game -p strobe-core`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
