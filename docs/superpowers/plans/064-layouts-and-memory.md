# Settings count in the window, and layouts by name
<!-- dangle: depends=063 -->

Read first: `AGENTS.md`, `docs/design/settings.md`, `docs/design/window.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

The window uses the settings, and an edit of a file from outside shows within a second. What it remembers lies in readable YAML outside the project, no longer in the app's hidden storage. The panel can stand left or right, its width can be dragged, and layouts can be saved and picked by name.

Files: `ext/strobe-native/src/lib.rs`, new `src/memory.rs`, `src/stage.rs`; new `src/settings.ts`; `src/tabs.ts`, `src/studio.ts`, `src/panel.tsx`, `src/top.tsx`, `src/commands.ts`, `App.tsx`; `crates/strobe-core/src/settings.rs`, `editor.rs`; `docs/design/window.md`; new `Settings.test.tsx`.

## The engine's side

One `Settings` for the program, opened again with each project. On `Studio`, JSON in and out:

```rust
pub fn settings() -> String;                    // every setting: { name: { value, from, file, line, changed } }
pub fn settings_new() -> Option<String>;        // calls look(); something only when a value or a mistake changed
pub fn set_setting(name: String, value: Option<String>, here: bool) -> Result<String, String>;
pub fn remember(what: String, value: String);   // "window" or "project"
pub fn remembered(what: String) -> Option<String>;
```

`src/settings.ts` keeps one signal for each name (`setting<number>("look.text")`), so a view is drawn again only for its own setting. The look round of every second (`look` in `tabs.ts`) calls `settings_new`, also without a project. Mistakes in your own files are shown once each as a message with **Open** (`openPath` for now) and are in the footer's problems, with the file's name.

| Setting | Where it counts |
|---|---|
| `look.text` | `pages.tsx` and `markdown.tsx`: the sizes there were made for 14, so scale them and the line height with it |
| `saving.after` | `SAVE_AFTER` in `studio.ts` |
| `playback.*` | how `looping` and `captionsOn` begin in a project that remembers nothing |
| `sound.on` | `Speaker::muted`. `STROBE_MUTE=1` still wins |
| `stage.around` | `stage.rs` and the view around the stage, which must have the same color |
| `drawing.*` | what an `Editor` draws with when it is opened. Give it to `Editor::open` as a value; the player's crates know nothing of it |
| `scene.*` | New scene in the window |
| `export.width` | the width the export dialog starts with |

## What is remembered

In the state folder (`Home::state`), written whole with `yaml::text`, half a second after the last change and when Strobe quits:

```yaml
# window.yaml
project: /home/me/my-game
window: { mode: normal, x: 100, y: 80, width: 1500, height: 920 }
layout: { panel: right, width: 276, show: files, share: 0.45, split: none, footer: true }
```

```yaml
# projects/my-game-3f9a21c4.yaml        the number is made from the whole path (FNV-1a, 32 bits)
folder: /home/me/my-game
sides:
  - { tabs: [docs/game-design.md, docs/ball.md], on: docs/ball.md }
front: 0
folders: { audio: closed }
loop: true
export-to: null
```

- The window's place: `state().placement` and `setPlacement` of nsh's `WindowRef`, which fits it to the screens there are. Not in tests.
- A file that cannot be read is as good as none. It is no setting, so nobody is told.
- **Taken over once:** no file for a project yet, but `Storage` has `tabs:<path>`: use it, write the file, remove the item. The same for `project`.
- **Tests:** `STROBE_STATE=fresh` makes a new folder for each start of the app and puts its name into nsh's `Storage` under `state`; a start that finds a name there uses that folder. So `open("./App.tsx", { storage: before.storage() })` goes on where the other stopped, and the tests in `App.test.tsx` stay as they are. `scripts/test.sh` sets it for the window's tests.

## Layouts

`SETTINGS` gets the fields of `layouts.yaml` in `settings.md` (`layouts.*.panel` and so on), a way to give defaults for whole names (`NAMED`), and three of them:

| Name | |
|---|---|
| Drawing | panel right 276, both, share 0.45, no split |
| Code | panel left 260, files, no split |
| Directing | panel right 276, files, split 0.45 |

- Picking one changes what is seen at once: `panelOn`, `panelSide`, `panelWidth`, `panelBoth` or `panelTab`, `panelShare`, the split and its `ratio`, the footer. `split` with one tab makes an empty side; `none` puts all tabs together. No tab is closed.
- **View menu,** under a line: the layouts by name (at most 9), then **Save this layout**, which asks for a name in the dialog that names files; a name that is there is written over, and its file keeps its comments. In the finder: "Layout: Drawing". So `commands.ts` gets a second list that is worked out from the settings (id `layout:Drawing`); the menu, the finder and `bindKeys` take both lists.
- **The panel's border** can be dragged, 200 to 480. The top row measures with `PANEL` today: let both read one signal. At the left, the tools of a drawing stand between panel and page.
- Dragging and toggling change only what is remembered. `Hide the panel` and `Show both` work as today.

Add "Layouts" and "Remembered" to `docs/design/window.md`, and correct its lines "Left: nothing, except the tools" and "Remembered per project".

## Tests (`Settings.test.tsx`, through `scripts/hidden.sh`)

- With `preferences.yaml` written from the test: larger text, no loop, another color around the stage. Then written again while the app runs: it follows within 2 seconds. Picture of both.
- A broken file while it runs: the message with the line, nothing else changes; mended: the new values.
- Drag the panel's border, close, open again: the same width. The file in the state folder has it, and `layouts.yaml` does not exist.
- Pick Code, picture; Save this layout as "Night", change something, pick Night: as it was saved. Pictures at 1500 by 920 and 1000 by 640 with the panel left and a scene open.
- Old storage with `tabs:<path>` in `open`'s `storage`: the tabs are there, the file is written, the item is gone.
- `cargo test`: the names of project files for two folders called the same; a new scene with `scene.size` from the project over mine; a new ellipse with `drawing.outline`.

## Left out

The Preferences page (065), several windows, layouts in a project.

## When you are done

- Quick check while working: `scripts/hidden.sh nsh test --target linux Settings.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
