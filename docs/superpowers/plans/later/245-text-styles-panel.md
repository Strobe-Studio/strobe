# Making and changing text styles
<!-- dangle: depends=240 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

The project's text styles are made, changed and removed in the window, and every text follows at once. It carries out "Text styles" in `docs/design/text-and-boards.md`. Picture: `ui-mockup.html#font`, the panel "Text styles".

Files: new `crates/strobe-core/src/styles.rs`, `lib.rs`; `ext/strobe-native/src/lib.rs`; `src/studio.ts`, new `src/styles.tsx`, `src/properties.tsx`, `src/font.tsx`, new `Styles.test.tsx`.

## The engine: styles.rs

The styles are a file of the project, not of a scene. So they have their own small editor, with its own undo:

```rust
pub struct StyleBook { /* the project, Styles, the stamp, undo and redo lists */ }
impl StyleBook {
    pub fn open(project: &Project) -> Self;            // a missing file is an empty book with "Text"
    pub fn run(&mut self, c: StyleCommand) -> Result<(), String>;
    pub fn refresh(&mut self) -> Result<bool, String>; // an outside change
}
```

| Command | Does |
|---|---|
| `{"do":"add","from":"Title"}` | A copy with the name "Title 2"; without `from`, of `Text` |
| `{"do":"set","name":"Title","size":50}` | Any field of a style; `null` takes it out |
| `{"do":"rename","name":"Title","to":"Headline"}` | Also in every scene, clip and board that uses it |
| `{"do":"remove","name":"Title","instead":"Text"}` | Uses become `instead` |
| `{"do":"move","name":"Title","to":0}` | The order in lists |
| `{"do":"undo"}`, `{"do":"redo"}` | For this book |

- Each command writes the file at once, with `Project::write` and the stamp. When the file changed outside, read it again and run the command on that; the names decide.
- **Rename and remove** change other files. Collect all changes first, then write; open scenes are changed through their `Editor`, so they get an undo step and are saved in the usual way. Files with unread outside changes stop the command: "scenes/menu.scene.json changed just now. Try again." The answer says "Changed in 4 files."
- `Text` cannot be removed or renamed; everything falls back to it. A dragged number is one undo step (commands with the same name and field within 1 second are joined).
- `fn uses(project, name) -> Vec<(String, u32)>`: files and how many texts. Build on `Shelf` in `library.rs` (100), which walks through the files and remembers what has not changed, and write as `Scenes::rename_item` there does (save all, stamps, undo lists).

`strobe-native`: `Studio.styles()`, `Studio.runStyle(command)`, `Studio.styleUses(name)`.

After every change the open scenes read the styles again (they keep its stamp, 200), and `revision` goes up, so the stage changes while a number is dragged.

## The window: src/styles.tsx

A list of styles, shown in two places: in the right panel of a font page (240) as the section **Text styles**, and as a popover from "Edit styles" in the Style menu of Properties (235). The same component.

- One row for each style, 44 points high. Its name **written in its own font**, at its own size but at most 24 points, drawn by `strobe/font` with `part: "sample"` at one size (add the prop `size`). At the right in grey "Inter 46". On a font page the styles that use this font come first; the others are dimmed.
- Press a row to open it in place. Below it: **Name**, **Font** (a menu of the files in `fonts/`, each written in itself, and "Bring in a font"), **Size**, **Weight** (only with a range), **Line**, **Spacing**, **Align**, **If a letter is missing** (a list for `also`: add, drag, remove), and **Can change to** with check boxes: Numbers, English, West and Central Europe, Greek, Cyrillic, and a field "And these characters". Under it in grey: "For text that changes while playing. A finished game carries only these." That is `sets` and `chars`.
- In the row's menu (right click, and a button with three dots on hover): Copy, Remove. Remove asks "Used by 12 texts. What should they use?" with a menu of the other styles. Nothing is asked when nobody uses it.
- At the end **New style**.
- Ctrl+Z works on the book while the panel or the popover has the focus, as elsewhere for the page in front.

Values use `Scrub`, `Field` and the menus from `src/ui.tsx`; nothing new is made for them.

When a scene's text is selected, the open style is marked with the yellow line at the left that lists use for what is chosen.

## Also

- Properties, Text: a button "Make a style of this" shows when the text has its own `letters`. It asks for a name in place, adds the style, and the text uses it without `letters`.
- Selecting something in the scene and pressing a style's row with Ctrl gives it that style.

## Tests

- `styles.rs`: every command and its undo; rename with two scenes, a clip and one open scene; an outside change between two commands; a rename onto a taken name is an error; the file's other fields and their order stay.
- The file is written with one style per line, so changes are easy to read in git.
- Window (`Styles.test.tsx`): select a text, "Edit styles", drag the size, see the stage change while dragging, undo; new style with another weight, use it; remove it with "instead"; pictures of the list and of an open row.

## Left out

Styles for shapes and colours, styles that build on another style, sharing styles between projects.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core` and `scripts/hidden.sh nsh test --target linux Styles.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
