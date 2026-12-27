# The Library tab
<!-- dangle: depends=090 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

The right panel gets a third tab, Library: a preview, a list with kind and use count, and buttons below, as in Flash. It carries out "Library" in `docs/plan.md` and the lower right of the mockup (`#scene`); where the two differ, `docs/design/window.md` wins.

Files: new `crates/strobe-core/src/library.rs`, `lib.rs`, `scenes.rs`, new `tests/library.rs`; `ext/strobe-native/src/lib.rs`, new `src/preview.rs` there; `src/studio.ts`, new `src/library.tsx`, `src/panel.tsx` (the tabs), `src/tabs.ts` (`panelTab`, `Saved`), `src/finder.tsx` (the name box), `src/stage.tsx` (dropping), `src/commands.ts`, `docs/design/window.md`, `App.test.tsx` (the number of tabs), new `Library.test.tsx`.

## The engine: library.rs

```rust
#[derive(Serialize)]
pub struct Item { pub path: String, pub name: String, pub kind: &'static str, pub uses: u32 }
/// Remembers what each file uses, so only changed files are read again.
#[derive(Default)]
pub struct Shelf { seen: HashMap<String, (String, Vec<String>)> }
impl Shelf {
    pub fn items(&mut self, project: &Project, open: &[Editor]) -> Vec<Item>;
    pub fn users(&mut self, project: &Project, open: &[Editor], path: &str) -> Vec<(String, u32)>;
}
```

- Items are the files in `library/`, `art/`, `audio/`, `music/` and `fonts/`. `name` is the file's name; clips without `.clip.json`, everything else with its ending.
- `kind`: a clip with a label `up` is "Button", with a `length` above 1 "Movie clip", otherwise "Graphic"; PNG and other pictures "Bitmap"; SVG "Drawing"; then "Sound", "Music", "Font". Clips are read for this; keep that with the stamp too.
- `uses` counts things, not keys: one for each different id on a layer (at any depth) that shows the file, one for each entry in `audio`, one for each `set` value and setting's default. Files that are open count as they are now, unsaved changes included. A file that cannot be read counts as nothing.
- `Shelf` lives in `Scenes`. A project with a 5,000 frame scene must not be slow: read a file again only when its stamp has changed, and time it in a test.

**Rename:** `Scenes::rename_item(path, name)` saves all open files, refuses when one has a conflict, moves the file, then changes `src`, `set` values and settings' defaults in every file that used it, each written with its stamp. If one fails, say which; the others stay done. Never over an existing file. A clip's own `name` follows. Open editors read their files again, and their undo steps are kept but must not bring the old name back: change it in the undo and redo lists too.

**Delete:** `Scenes::delete_item(path)` moves the file to the system's bin with the `trash` crate (MIT; check that it builds here). When it is used: the window asks "Ball is used 3 times, in first-bounce and Dog. Delete it anyway?"

Native: `libraryItems()`, `itemUsers(path)`, `renameItem(path, name)`, `deleteItem(path)`, answers as JSON text like the others.

## The preview

A second GPU view, `strobe/preview`, in `preview.rs`, registered in `native()` beside the stage: props `path`, `playing`, `ratio`, `revision`. It has its own `Painter` and `Board`, reads the clip with the same function as `strobe render`, only when the path or `revision` changes, and draws it fitted with a margin of 10 on white, as the mockup shows. Do not hold the `open()` lock while reading files. Clips play in a loop when `playing`, otherwise frame 1. PNG and SVG files are shown as one shape filling the box. For sounds, music and fonts the box shows the icon and the size of the file.

## The window: library.tsx

As in the mockup, top to bottom:

- **Tabs** of the panel, in this order: Files, Library, Properties, looking as the two do now. Files and Library are always there and Properties comes and goes at the end, so no tab moves. The choice is remembered (`panelTab`). "Show both at once" has Files or Library above, the one used last, and Properties below. Without a stage the panel keeps Library when it was open. Change the "Right" and "Files has no Library" lines of `docs/design/window.md` to say this.
- **Preview,** 112 points high, rounded, with small Play and Stop buttons at its top right for clips and sounds.
- **List** with three columns: Name (with icon), Kind, Uses. Pressing a column's title sorts by it, again turns it round; at first by kind in the order above and then by name. Rows are 24 points high. The list must be virtualised. The picked row is blue as in the mockup. Up and Down move, Enter opens.
- **Search:** typing while the list has the focus filters by name; a small field shows it, Escape clears it.
- **Bottom row:** New clip (+; the name box in `src/finder.tsx`, opened by `naming`, then `make("clip", name)`), Rename, Used in (i), Delete. "Used in" shows a small list of files with counts; pressing one opens it.
- Right click: Open, Place on stage, Rename, Used in, Delete, Copy path.
- **Drag a row onto the stage** to place it there: a clip with `add_clip`, a PNG or SVG with `add_shape` (`pixels`, `art`) at its own size. nsh has `dragValue`, `dragPreview` and `onDrop` on every view. `onDrop` gives the place in the stage's view; `add_clip` wants it in the scene, so give `add_clip` and `add_shape` the optional view numbers that `pointer` has and convert in Rust. "Place on stage" and Enter with Ctrl do the same without a mouse. Dropping must leave the Library open: `src/stage.tsx` brings Properties forward only after drawing or selecting with the pointer.

Refresh the list when the project's files change and after saving, and only while the tab is shown.

Nothing here? "Press + to make a clip, or drop pictures here." (110 adds Turn into a clip and says so here.) Dropping PNG and SVG files brings them in with `Project::bring` (080).

## Tests

- Engine: kinds; uses at depth, over three keys (one use), in a clip, in `set`; an unsaved change counts; `users`; rename changes every file and the undo list; rename onto an existing name is refused; nothing is lost when a file has changed on disk meanwhile.
- 200 clips and one scene of 5,000 keys: the second call to `items` takes under 20 ms in a release build. Print the time.
- Window: open the tab, see "Ball" (make it first with New clip and draw something in it), pick it, picture of the preview, drag it onto the stage and see Uses go up, rename it, picture. One picture at 1000 by 640: the list must still show at least 4 rows. `App.test.tsx` counts `role:tab` twice, the panel's tabs included: 5 becomes 6.

## Left out

Folders in the library (files in subfolders are listed flat, with the folder in grey after the name), opening a clip and coming back (110), marks (185).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core` and `scripts/hidden.sh nsh test --target linux Library.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
