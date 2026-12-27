# Changing the game while it plays, and actions in the window
<!-- dangle: depends=547 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/window.md` and `.agents/skills/nsh-window/SKILL.md`.

## Goal

A saved change to code, a clip or a scene shows in the running game at once, without losing the place one had reached. And the things from 505 that need no code can be set in the window: actions on frames and what a button does.

Files: `crates/strobe-game/js/strobe.js` (`reload`), `src/quick.rs`, `src/world.rs`; `crates/strobe-code/src/open.rs`, `crates/strobe-core/src/live.rs`; `ext/strobe-native/src/game.rs`; `crates/strobe-core/src/editor.rs`, `scenes.rs`; `src/properties.tsx`, `src/timeline.tsx`, `src/play.tsx`, `src/studio.ts`; new `crates/strobe-game/tests/reload.rs`, new `Actions.test.tsx`.

## New code

`Live` looks at the stamps of the files it has read, in the way the window looks for outside changes. A change is taken in between two steps.

**Code:** run `program` again. Something wrong: the old game goes on, and a line at the lower edge says `library/Ball.ts:12 …`, with Open. Fine: the changed modules and all that import them get a new name for the engine (`strobe:library/Ball?2`) and are loaded. Then `reload(classes)` in `strobe.js`:

1. For each object whose class changed: `Object.setPrototypeOf(object, newClass.prototype)`. Its values stay.
2. New fields: make one spare object of the new class, not joined to the world, and give the object those fields it does not have. Fields whose first value in the file changed keep the running value.
3. Functions given to `on` stay the old ones, since a function cannot be exchanged. `start` is **not** called again. When a changed file has a call of `on(`, say: "What is written in on(…) changes after Start again."
4. Files in `logic/` hold values that outlive scenes. When one of them changes, its values begin anew; say so: "logic/score.ts was loaded anew. Its values start over."
5. A class for a clip that had none, a changed list of private fields (`#x`), or an error while exchanging: the scene starts again with the same data, and the line says "Started again".

Two kinds of answer, always shown for 3 seconds: "New code: Ball" or "Started again: …".

**Clips and scenes:** exchange the `Arc<Scene>` in `World`. Nodes keep their number when layer and shape id are still there; others come and go in the next step. A timeline that became shorter: the last frame. Properties set by code stay.

**Drawings, sounds, tables:** read anew when next used.

An edit on the stage while the game plays beside it works through the same way: it is saved, and the game follows. That is the fun of it: put them side by side, move a wall, and see.

## Actions on frames

In the timeline, the row of labels (where 050's labels show) also shows `calls`: a small mark with the name: `land`, `stop`, `→ level-2`. Several on a frame: the first and "+1". In the engine: `{"do":"set_calls","at":13,"calls":[{"call":"land"}]}` with undo; moving a label's frame or adding frames moves calls as it moves labels.

Properties, with nothing selected and the cursor on a frame: **When it gets here**, a list of rows and a plus. Each row: what (Call a method, Stop, Play from, Go to, Play a sound, Open a link) and its value. For a method the menu offers the names in the scene's or clip's own class (510's parser; methods without parameters), and **New method…**, which writes an empty one at the end of the class and opens it. If there is no file: it makes one with the class (`strobe_code::starter(path, name)`: import, class with `<"Name">`, empty `start`).

## What a button does

Properties of an instance: **When pressed**, the same row, one only; **Says**, for screen readers, only when the clip has the label `up`; **Off**. In the Library, on a clip: **Write code**, which opens the `.ts` or makes one. The same in the tab's right-click menu for scenes. Clips with code have a small `{}` in the list.

**New button** in the Library: a clip with labels `up over down` at 1, 2, 3, a rounded box and a text `{label}`, with the settings `label` and `color`. (If text is not there yet, without it.)

## Tests

- `tests/reload.rs`: a changed number in `update` counts from the next step and `x` goes on from where it was; a new method; a new field; a broken file keeps the old game; a changed `logic/` file; private fields start again; a wall moved in the scene file; a clip taken out.
- 200 changes in a row do not grow memory by more than 20 MB.
- `set_calls` with undo; frames put in before it.
- `Actions.test.tsx`: give a button Go to level-1, save, Play, press, arrive. Add Call a method on frame 13 through New method, write a `game.say` in it, and see the line come. Change code beside the running game and see "New code: Ball".
- Pictures of Properties and the timeline. The labels and marks do not cover each other at 1000 by 640.

## Left out

Going back in time, changing values of a running game by hand, keeping `logic` values over changes.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick --test reload && scripts/hidden.sh nsh test --target linux Actions.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
