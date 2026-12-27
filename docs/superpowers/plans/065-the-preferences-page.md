# The Preferences page, with shortcuts
<!-- dangle: depends=064 -->

Read first: `AGENTS.md`, `docs/design/settings.md`, `docs/design/window.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Ctrl+, opens a tab where every setting can be found, understood and changed, and each shows where its value comes from. Shortcuts can be changed there too. The page is made from the list of settings: a new entry in the list is on the page by itself.

Files: new `src/preferences.tsx`; `src/settings.ts`, `src/tabs.ts`, `src/panes.tsx`, `src/pages.tsx`, `src/commands.ts`, `src/icons.tsx`; `crates/strobe-core/src/settings.rs`, new `src/window.json`; `ext/strobe-native/src/lib.rs`; `scripts/test.sh`; `docs/design/window.md`; new `Preferences.test.tsx`.

## A tab that is not a file

A tab's key is a path today. Now it may also be `strobe:preferences`, or `mine:preferences.yaml` for one of your own settings files. Write one function `isFile(key)` (no colon before the first `/`, and a file of the project) and use it wherever `tabs.ts` asks for a file: closing tabs whose file is gone, `kindOf`, `nameOf` ("Preferences"), the footer's buttons, Copy path. The tab is remembered like others. Later plans put the Play tab, agents and takes there the same way; if one of them is in already, use what it made.

`mine:<file>` opens the text editor on a file in the config folder: `Studio.read`, `write` and `stamp` take such names, only for the seven known files. `keys.yaml` is not opened in a tab.

## The page

Command `preferences`, "Preferences", menu Edit after a line, `mod+,`. One column of at most 760, calm, few lines. On top a search field that has the cursor. At the left the parts, as plain words: General, Look, Stage and grids, Layouts, Shortcuts, Agents, Models, Export. **A part without a single setting in the list is not shown,** and neither is a word about what may come: so Agents and Models are not there yet, and "Stage and grids" holds only the stage and drawing until 132.

One row for each setting: its `about` as a sentence, the control, and dim behind it where the value comes from when it is not the default: "Mine", "This project", or for a scene "The open scene has its own".

| Kind | Control |
|---|---|
| YesNo | a switch |
| Number | `Scrub`, with its limits |
| Color | the swatches Properties uses, with none where allowed |
| Choice | buttons side by side, a menu from 5 on |
| Words, Size | a field, two numbers |

- Every change counts at once and is written at once; a drag when it is let go. There is no Save button.
- A changed setting has a small yellow dot at its left. A press on it puts it back (`unset`).
- Where `place` is Both and a project is open: a switch **Mine | This project** on the row. It shows which one is being changed; "This project" is dim until the project has a value of its own. When the project's value wins, the row for Mine says so: "This project uses 12."
- A right press on a row: **Put back**, **Copy its name**, **Open the file**. Open the file goes to the line: `openAt(path, line)`, with `setSelections` and `scrollToLine` of nsh's editor (its lines count from 0). Without a line there, the file opens at its end. Let the footer's problems use `openAt` too, for files in the text editor.
- A mistake in a file stands above the rows it is about, in the engine's words, with **Open the file**. While a file is broken its rows cannot be changed.
- Search looks in names, sentences and the names of commands, over all parts, and shows the parts' names as headings.
- The page says at the bottom where the files lie, with **Show in file manager**.

**Layouts:** one row for each name with a small drawing of it (three boxes), Use, Rename, Remove; Strobe's own can only be used or put back.

## Shortcuts

`SETTINGS` gets `shortcuts.*` with the new kind `Keys`: a stroke, a list of at most 3, or `none`. The engine checks the form: `ctrl`, `shift`, `alt`, then one key by its name; `mod` is read as `ctrl`. **f1 to f24 are refused:** "Strobe does not use function keys. Pick another."

It has to know the commands. `crates/strobe-core/src/window.json` is a kept copy of the window's list: `[{ "id", "label", "menu", "keys" }]`. The window makes it: with `STROBE_COMMANDS_OUT=<file>` it writes its list there at the start. `scripts/test.sh` does that in its hidden run and compares; when they differ it fails and says which line to run to copy it. An id that is not in it is told with the nearest known one. 069 builds on this file.

- `bindKeys` binds from default and setting together, and again when a setting changes; take the old bindings away with the functions `keymap.bind` gives back. Menus, tooltips, the finder and the list under Help show the keys as they are now: read them through one function `keysOf(id)`.
- **On the page:** the commands by menu, each with its keys. A press on the keys says "Press the new keys", takes the next stroke, Escape leaves, Backspace makes it none. Record it with `captureKeys` of nsh so that nothing else runs meanwhile. Taken already: "Ctrl+D is Split. Use it here?" and then the other has none. A plain letter is allowed and does not work while writing, which the page says.
- The Help list stays and gets **Change…**, which opens the page there.

## Tests (`Preferences.test.tsx`, through `scripts/hidden.sh`)

- Ctrl+, opens it, and again brings it to the front. It comes back after a restart. It stands beside a scene.
- Change `drawing.width`: the file has the line and its comments, the dot is there, a new line on the stage is that wide; put back: the line is gone. The same for this project.
- Search "loop": one row. Edit the file from the test: the page follows.
- A wrong value in the file: the sentence, and Open the file puts the cursor on its line.
- Split on another key: the new one works, the old one does not, the menu shows it. A key that is taken. A function key is refused, on the page and in the file.
- A test's own list with one more setting of each kind shows a row for each: nothing in `preferences.tsx` names a single setting.
- Pictures of General, Layouts, Shortcuts and a search, at 1500 by 920 and 1000 by 640 and beside a document. Compare them with `docs/design/ui-mockup.html`: it should look as calm.

## Left out

Grids (132), agents, models and keys (066), a language, a light look, sharing settings between computers.

## When you are done

- Quick check while working: `scripts/hidden.sh nsh test --target linux Preferences.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
