# Editing settings, ties and pins
<!-- dangle: depends=110 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

People can give a clip settings, tie shapes to them, pin shapes to its edges, and fill the settings in for each instance. The format and drawing are done in 060. It carries out "Settings: one button, many labels" in `docs/design/library.md`, all but text.

Files: `crates/strobe-core/src/editor.rs`, new `settings.rs`, `library.rs`, `scenes.rs`, new `tests/settings.rs`; `ext/strobe-native/src/lib.rs`; `src/studio.ts`, `src/properties.tsx`, new `src/settings.tsx`, `src/library.tsx` (dropping a row), new `Settings.test.tsx`.

## Commands, in the clip

| Command | Does |
|---|---|
| `{"do":"add_setting","setting":{"name":"color","type":"color","value":"#ffcf3f"}}` | Adds one at the end. |
| `{"do":"change_setting","name":"color","setting":{...}}` | Changes type, value, limits, options, not the name. A new type removes ties and a default that no longer fit, and the `note` says which. |
| `{"do":"move_setting","name":"color","to":0}` | Order. |
| `{"do":"tie","part":"fill","setting":"color"}` | Ties that part of the selected shapes, **in every key of the layer that has their id**, so it holds in `up`, `over` and `down`. `"setting": null` unties. For `show` with a choice: `"setting":"mood=angry"`. |
| `{"do":"pin","edges":["left","right"]}` | The same for pins; also in every key. The first pin sets the clip's `"resize":"pins"`; an empty list removes the pin. |
| `{"do":"resize","how":"pins"}` or `"scale"` | The clip's own `resize`. |

**Tying keeps the look:** when a tied fill's colour differs from the setting's default, the shape follows the setting at once; the shape's own `fill` is set to the default as well, so the file reads the same as it looks.

## Commands, on an instance

- `{"do":"set","name":"color","value":"#22c55e"}` on the selected instances, in every key with their id. A value equal to the clip's default is removed from `set`. `{"do":"unset","name":"color"}` goes back to the default. The type is checked, with loops for a clip (090).
- `{"do":"tie","part":"set.label","setting":"okLabel"}` passes one on, when the open file is a clip.

All are undo steps. A drag in a colour or number field is one step.

## Renaming and removing

These change other files, so they are not commands of one editor but functions of `Scenes`, as in 100's `rename_item`, and use its way of writing (save all, stamps, undo lists):

- `rename_setting(clip, from, to)`: changes the clip, its ties, and `set` and `set.x` in every instance everywhere.
- `remove_setting(clip, name)`: takes it out of the clip and unties. What instances had set stays in their files until they are next changed; it does nothing there, and `strobe check` names it.
- `setting_users(clip, name)`: the instances that set it: `[{ path, name, value }]`. The window shows this before either: "3 buttons set this: playButton and quitButton in menu, okButton in Dialog."

A name that is not allowed (060) gets its message under the field, for example "A clip already has something called play. Choose another name."

## The window

**An instance's fields** (`src/settings.tsx`, a section "Settings" right under Properties, shown first when the clip has any): one row for each, with the name as written in the clip.

| Type | Field |
|---|---|
| `text` | a line of text; Enter or leaving it keeps it. The stage shows nothing of it until step 3 draws text |
| `number` | `Scrub` with its limits |
| `yesno` | a check |
| `color` | swatch and hex, the same piece as for a fill (`Colour`, private in `src/properties.tsx` today; export it) |
| `choice` | a menu |
| `picture`, `clip`, `sound` | the file's name, a button to pick from the library, and "None". Dropping a row of the Library on it works too, when the panel shows both parts. |

A value the instance set itself has a small dot before its name and, on hover, a button "Back to the default". With several instances of one clip selected, a field shows the value when they agree and is empty when not, and sets all.

**In a clip,** with nothing selected, a section "Settings" lists them: name, type, default, a drag handle for the order, and Add. Removing and renaming go through the question above.

**Ties:** beside Fill, Outline, Opacity, a shape's visibility, and the Clip or picture file, a small link button. Pressing it lists the settings that fit, "New setting..." and "Not tied". A tied field shows the setting's name in a coloured chip instead of the value. The chip's colour is the accent colour.

**Pins:** in Position and size, inside a clip, a small square with four edges to press, like the anchors in other tools; below it a check "Keep corners when resized" for `resize`.

## Tests

- Engine (`tests/settings.rs`): each command and its undo; a tie reaches every key; a default value is not kept in `set`; a changed type unties and says so; renaming changes two scenes and one clip on disk and in an open editor; `setting_users`; a pinned background is 260 wide for an instance of 260.
- Window: make a clip from a rectangle and an ellipse, add a colour setting, tie the rectangle's fill, go back, place a second instance, give one green and the other a greater width with pins on. Picture: two buttons, two colours, round ellipse in both. "Back to the default" works.

## Left out

Showing `{label}` and growing with the text (step 3), playing sounds, code properties and types (step 8), settings on scenes.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core` and `scripts/hidden.sh nsh test --target linux Settings.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
