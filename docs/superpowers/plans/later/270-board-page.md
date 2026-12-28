# The board page
<!-- dangle: depends=260 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Boards open in the window: an endless page with frames, where every tool draws at once. It carries out "Boards" in `docs/design/text-and-boards.md`. Picture: `ui-mockup.html#board`.

Files: `src/studio.ts`, `src/panes.tsx`, new `src/board.tsx`, `src/stage.tsx`, `src/tools.tsx`, `src/properties.tsx`, `src/commands.ts`, `src/icons.tsx`, `src/files.tsx`; `ext/strobe-native/src/lib.rs`; `docs/design/window.md`, new `Board.test.tsx`.

## Opening

- `"board"` joins `Kind` in `src/studio.ts` and the table in `docs/design/window.md` ("board | boards/*.board.yaml | tools and an endless page"). The icon is the mockup's. Its name shows without `.board.yaml`.
- "New board" in the File menu and in the Files list's "New" menu, over `Studio.addBoard`.
- A board uses the same stage as scenes (`openScene`, `useScene`, undo, saving, conflict bar). Refactor `ScenePage` just enough that `BoardPage` in `src/board.tsx` can use the same `Stage`, with no timeline below.
- At the first opening the view fits everything. After that each board keeps its look while the window is open.

## The page

At the left the tools, as for a scene, with **Frame** (F) after Move. Below the stage nothing: the page fills the height.

On the stage, drawn by the window over the engine's picture so words stay sharp and one size at every zoom:

- **Title** above each frame at its left corner: the name in 13 points, semibold. At its right end: a shot's length ("0.3 s") or the kind ("Screen") in grey. A guess shows the kind with a question mark: "Shot?". Below 25 % zoom only the name; when the frame is narrower than 60 points, nothing.
- **Note** below the frame: up to 3 lines of 13 points in `text-muted-foreground`, as wide as the frame.
- The engine's state sends for a board `frames: [{id, name, kind, guess, seconds, note, at: [x, y, w, h]}]` in view points, only for those that can be seen. While moving or zooming, titles and picture must not drift apart: take both from the same state, and check it in a picture during a drag.
- Double click on a title, or Enter with the frame chosen: rename in place. Double click on the note, or on the empty line below a chosen frame ("Add a note"): write there. Tab goes on to the next frame's note.
- A chosen frame has a yellow edge of 2 points and 8 handles.

At the top left of the page, as in the mockup, the words "Draw anywhere" show in grey on an empty board only, and go with the first line drawn.

At the top right of the stage: **Play the shots** (from 290; do not show it before) and the zoom label from 130 at its usual place.

## Properties

With a frame chosen, the section is called **Frame**:

- **Name**, a field.
- **What it is:** a menu Shot, Screen, Character, Sketch. A guess shows "Shot" with "guessed" in grey beside it. Choosing anything, also the same, makes it certain.
- **Lasts** (shots only): a scrub number in seconds with one decimal, 0.1 to 600.
- **Sound** (shots only): the sounds as rows with a small Play button, start ("at 0.1 s") and remove; "Add a sound" opens a menu of the files in `audio/`. A sound dropped on a frame does the same.
- **Color**: the frame's own, white at first.
- **Note**, a field with several lines.
- Position and size, as for shapes.

With several frames chosen: What it is, Lasts, Color, and "3 shots, 4.2 seconds". With nothing chosen the section **Board**: the game's screen size, "9 shots, 24 seconds", and "3 are guesses".

## Handy things

- Duplicate (Ctrl+D) with a frame chosen copies it with its contents. That is how shots are drawn: copy the last, change a little.
- Alt+Left and Alt+Right with a frame chosen: earlier or later in the order. (Alt+arrows nudge shapes, 134; a frame has this instead. Dragging moves it.)
- Ctrl+2 zooms to the chosen frame; "Next frame" and "Previous frame" in View, with Page Down and Page Up, go to the frame and fit it.
- Clips from the Library, pictures and text go on a board as on a scene.
- What the tools leave out on a board: keyframe commands are off in the menus, as when no scene is open. `Space` does nothing until 290.
- Focus mode (`Ctrl+.`) leaves only the page.

Grids and snapping (132, 134) work here; a frame's edges and middles count as page edges for snapping.

**Notes** (074): a hook for `on: {shot}` and `on: {shot, area}`: **Note** in the right click menu of a frame, hold C and drag for an area, and a yellow dot at the name of a frame that has one.

## Tests (Board.test.tsx)

- New board, see three empty frames, picture.
- Without any click before: press N and draw in the second frame, over its edge, and on the open page. All three lines are there at once.
- F, drag a frame; rename it; add a note; make it a Screen, the question mark goes. Undo each.
- Drag a frame by its title: its drawing goes along.
- Ctrl+D on a frame; the copy is right of it.
- Zoom out to 10 % and in to 400 %: pictures; titles stay readable and do not cover each other in a row of frames.
- A board of 200 frames with 20 shapes each: moving the view stays under 16 ms a frame in a release build. Print the time.
- Close, open again: the file is the same, and an edit from outside shows at once.

## Left out

The list of layers (294), links to the script (292), arrows (280), playing (290), takes on a board (775), pages or sections, a small map of the whole board.

## When you are done

- Quick check while working: `cargo test -q` and `bin/hidden nsh test --target linux Board.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/`.
- Say plainly what you did not test. Do nothing from "Left out".
