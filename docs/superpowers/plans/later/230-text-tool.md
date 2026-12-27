# The text tool: typing on the stage
<!-- dangle: depends=220 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

People place text and type it directly on the stage, in place, with a cursor and a selection drawn there, as in Flash. It carries out "Typing on the stage" in `docs/design/text-and-boards.md`. How the text looks, and the panel for it, is 235.

Files: `crates/strobe-player/src/text.rs`; new `crates/strobe-core/src/writing.rs`, `editor.rs`, new `tests/text.rs`; `src/studio.ts`, `src/tools.tsx`, `src/stage.tsx`, new `src/writing.tsx`, `src/icons.tsx`; `docs/design/window.md`; new `scripts/typing.sh`, `scripts/test.sh`.

## First: a short trial

nsh has no text field that could lie turned and zoomed on our stage, so a view of our own takes the typing and the engine draws the cursor. This is what nsh 0.11.1 offers for that. "Read" is from its source, "tried" is from a small app on the hidden screen on Linux, typed into with `wtype`.

| Fact | How known |
|---|---|
| A `focusable` view with `onTextInput={(e) => e.text}` gets each typed character once: `v A é 漢` and space. | tried |
| Holding a key repeats, both for letters (`onTextInput` again) and arrows (`repeat: true`). | tried |
| Arrows, Home, End, Backspace, Delete, Enter, Tab, Escape and Ctrl+A, C, V, Z come to `onKeyDown` when `captureKeys` lists them. Names: `ArrowLeft`, `Backspace`, `Enter`; `modifiers` has `control`, `shift`, `alt`, `platform` (not `ctrl`). | tried |
| While that view has the focus, shortcuts with `when: "notEditing"` (tool letters, Space, undo) stand still, and `when: "always"` (Ctrl+S) go on working. | tried |
| The focus stays when the view is moved after each letter. | tried |
| `Clipboard.readText()` and `writeText()` from `nsh` work with two lines and `é漢`. There is no `onPaste` for such a view. | tried, read |
| `onCompositionChange({ composing, text })` tells what an accent key or an input method is composing. | tried with an accent key |
| **The order differs from the manual:** the end (`composing: false`) came **before** the finished `é` in `onTextInput`. Handle both orders. | tried |
| An accent key gave a plain `e` with GTK's usual input module on the hidden screen, and `é` with `GTK_IM_MODULE=gtk-im-context-simple`. nsh's own `Input` did exactly the same, so it is no fault of the custom view. | tried |
| The list of candidates (Chinese, Japanese) opens at the **top left of the view that listens**. So that view is small and stands at the cursor. On Linux the place is told again at every key. | read |
| nsh drops where the cursor is inside composed text, and gives the input method none of the text around it. We draw the cursor at the end of the composed part. | read |
| Losing the focus, taking the view away or its listener ends a composition. So the view must not be built anew while writing. | read |
| `app.keyboard.press` in `nsh test` does **not** reach such a view on Linux ("no focused text field to type into", and nothing for arrows). `app.type` and `app.compose` are for `Input` only. | tried |

Not known: a real input method, macOS and Windows (their code in nsh has the same two events), a keyboard with a layout other than US.

**The trial, before anything else.** Write `src/writing.tsx` with only the listening view (below), on the stage of the real app, printing what it gets, and `scripts/typing.sh` that types into it. Type `vA é漢`, the keys of the table, Ctrl+C and Ctrl+V, an accent key with `GTK_IM_MODULE=gtk-im-context-simple`, and hold a letter for 1.5 seconds. Do it while the state changes with each letter, as it will in earnest.

**Fall back to the field of the last section only if, after a repeat, one of these is true on Linux:**

1. a typed character does not arrive, arrives twice, or in the wrong order;
2. the view loses the focus while the stage draws anew, and focusing it again loses characters;
3. a tool letter or Space still acts while writing;
4. composed text never arrives finished, although nsh's own `Input` gets it in the same run.

No reason to fall back: the candidates open in a slightly wrong place, an accent key that fails in `Input` too, or something that only the test tools cannot do. In your report say what the trial gave, line by line, and which way you took. Do not build both.

## Where letters stand (text.rs)

`parley` already knows this: `Cursor` and `Selection` in `parley::editing` have `from_point`, `word_from_point`, `next_visual`, `next_visual_word`, `next_line`, `line_start`, `geometry` and more, right to left included. Do not write it yourself, and do not take its `PlainEditor`: words, undo and styles are ours.

```rust
/// A text laid out for writing in: the same layout lay() draws, kept.
pub struct Placed { /* parley's layout, its shift in the box, the scale of "shrink" */ }
impl Fonts { pub fn place(&mut self, words: &str, look: &Letters, fit: Fit, size: [f32; 2]) -> Placed; }
impl Placed {
    pub fn caret(&self, s: &Selection) -> [f32; 4];          // from the box's corner, 0 wide
    pub fn boxes(&self, s: &Selection) -> Vec<[f32; 4]>;     // one or more for each line
    pub fn at(&self, x: f32, y: f32) -> Selection;           // and word_at, line_at, extend_to
    pub fn go(&self, s: &Selection, go: Go, keep: bool) -> Selection;
}
```

`lay` and `place` share the function that builds the layout, so the cursor can never stand beside the letters. Traps: an empty text, and one that ends in a line break, still need a cursor of one line's height, at the side `align` says; an offset is in bytes and never inside a character (`é` from two parts and a family emoji are one step).

## Writing (writing.rs)

`Tool::Text`: **click** on an empty place makes a text with `"fit":"line"`, 200 wide, one line high, with its corner at the click. **Drag** makes a box in which words wrap. **Click on a text** starts writing with the cursor at that place. With the Select tool, a double click does the same, and Enter on a selected text selects all its words.

A new text uses the style used last in this project (`Text` at first) and the current fill; when that is "none", `#1f2430`. When writing ends and it is still empty, it goes away and leaves no undo step.

```rust
pub struct Writing { id: String, at: Selection, composing: String, steps: Vec<Step>, new: bool }
```

| Command | Does |
|---|---|
| `{"do":"write","id":"shape-4","text":"Hello"}` | Sets all words, one undo step. For agents and the panel. |
| `{"do":"writing","id":"shape-4"}`, `{"do":"writing","done":true}` | Begins, ends. |
| `{"do":"type","text":"a"}` | In place of what is selected. Also for pasting. |
| `{"do":"compose","text":"に"}` | Shows it at the cursor, underlined; `""` takes it away. Never saved, never an undo step. |
| `{"do":"erase","go":"left"}` | What is selected, else from here to where `go` leads. |
| `{"do":"caret","go":"left","keep":true}` | `left right up down word-left word-right line-start line-end start end all`; `keep` extends the selection. |

- `067`'s `EXAMPLES` gets one for each. `strobe change` refuses all but `write`, as it does `pointer`: "Use write to set the words."
- **Pointer** while writing: press sets the cursor, dragging selects, Shift extends, a double click takes the word, three clicks the line. Turned, skewed, zoomed, in a group or in an open clip: use the way back from the stage to the shape that `hits` uses.
- **Words with `{ }`** show as they are written while writing, `Score {score:,}`, and filled in again afterwards.
- **Undo** while writing goes back by words: a step ends at a space after a letter, at a pause of 1 second, when the cursor is moved, at pasting and at a change from typing to erasing. When writing ends, all of it is **one** undo step of the scene. With nothing left to undo, undo does nothing.
- Pasted text: `\r\n` becomes `\n`, a tab becomes a space, other control characters go. At most 20,000 characters in one text.
- Writing ends with Escape, Ctrl+Enter, a press on the stage outside the text (which then also does what it normally does), another tool, another frame, another file. What was written stays. Pressing something in a panel does **not** end it, so a value or a size can be put in halfway.
- The file changed outside meanwhile: when the text is still there with the same words, go on; otherwise end, and the usual rules for outside changes hold.
- `hits` takes a text's box, not its outlines, so thin letters are easy to press. For `"fit":"line"` the selection frame is the words' own box (`Laid.bounds`).
- Copying a selected text shape gives its words as plain text beside 075's own format, and pasting plain words on the stage makes a text.

**Drawing.** In the layer above the scene where handles are drawn: the selected boxes in the selection colour at 30 %, the composed part with a line under it, the cursor 1.5 points wide at every zoom, in the text's colour, or the selection colour when the text has no fill. The box has a thin frame; its handles are hidden. The cursor blinks, 530 ms on and off, and stands still for 530 ms after each key. Nothing blinks without the focus. Only the blinking may ask for a new picture while nobody types.

`state().writing`: `{id, caret: [x, y, h], selected, composing}`, `caret` in points of the stage's view, `selected` the selected words; `null` otherwise.

## The listening view (writing.tsx)

Inside the stage's own view: 2 points wide, as high as the cursor (at least 12, at most 60 points), no colour, placed at `caret`. It stands behind one `computed` that only says whether somebody writes; its place is a style that changes. It takes the focus when writing begins and when the stage is pressed while writing.

- `onTextInput` sends `type`, `onCompositionChange` sends `compose`.
- `captureKeys` for: the arrows alone, with Shift, with Ctrl (Alt on a Mac) for words, Home and End with Shift and Ctrl, on a Mac Cmd with arrows; Backspace and Delete, with Ctrl for a word; Enter; Tab (does nothing, so the focus does not wander); Escape; mod+A, C, X, V, Z, Shift+Z; mod+Enter. Check `isComposing`: such a key belongs to the input method.
- **Enter** makes a new line, in every text, as in Flash.
- Ctrl+V is answered later, since the clipboard is: take it only if the same writing is still going on.
- The caret near the edge of the view: the stage moves along by as much as is needed, not more.
- `src/tools.tsx`: Text, key **T**, after Line, and an icon `text` (a plain capital T). The pointer over the stage is `text`. Add T and the keys while writing to `docs/design/window.md`.

## Tests

- `tests/text.rs`, through commands: type "Hello", erase one, undo by words, done: one undo removes all of it. An empty text leaves no step. Selecting with `keep` and typing replaces. `é` from two parts and an emoji of several parts go with one erase. Up and down over a wrapped text. Compose, then `type`, in both orders of the table; compose and stop. `{label}` is shown raw while writing.
- For `left`, `center`, `right`, `shrink`, turned by 30 and in a group: a press on the middle of a letter's right half puts the cursor after it, and `caret` is within 0.5 of the letter's edge in `lay`.
- Arabic and English in one line: going right 20 times reaches the end, without a loop. (Use a font of the test's own only if Inter lacks the letters; else test the places of the empty boxes.)
- **Real keys:** `scripts/typing.sh` starts the app on the hidden screen with a copy of the example, types with `wtype`, and compares the saved scene with what it should be: T, press, `v r Hello`, arrows with Shift, copy, paste, Ctrl+Z, Escape. Traps of `wtype`: put `-s 300` before the first key, and `-s 60` between keys, or the first ones are lost. `scripts/test.sh` runs it when `wtype` is there, and prints one line when not. Pressing on the stage: with the app's own start-up test hook if there is one, else begin writing by a command.
- `Text.test.tsx` cannot type into the stage (see the table). It tests what the pointer does, and takes pictures with words set by commands: the cursor, a selection over 3 lines, a composed part, at 25 % and 400 %, turned.
- Cost: typing in a text of 2,000 characters takes under 8 ms a letter in a release build. Print it.

## The way out: a small field

Only when the trial says so. A field of nsh (`Input`, several lines) opens just under the text, above when there is no room, as wide as the text but at least 260 and at most 480 points, one line high and growing to 8. `bg-popover`, `border-border`, `rounded-md`, 14 points. The stage shows each letter at once in its real font. All words are selected when an existing text opens. Enter makes a new line; Escape, Ctrl+Enter and a press outside end it. `write` with `"done": false` while typing makes it one undo step. Then `writing.rs`, `Placed` and `scripts/typing.sh` are not built, `app.type` tests it, and `docs/design/text-and-boards.md` is changed to say so.

## Left out

The Text section of Properties, sizes and styles, settings that hold words (235); several looks in one text; text on a path; turning text into outlines; checking spelling; dragging selected words elsewhere; pasting with the middle button.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test text` and `scripts/typing.sh`.
- Every new test above exists and passes, and you have looked at the pictures in `.nsh/shots/`.
- Say plainly what you did not test. A real input method and a Mac or Windows keyboard need a person: say so. Do nothing from "Left out".

Done when: `scripts/test.sh`
