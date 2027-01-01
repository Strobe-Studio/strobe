# The window

The picture is `ui-mockup.html` (open it in a browser and click around). Where the two differ, this file wins. The mockup shows later steps too; "Now" below is what step 1 builds.

## Layout

- **Top row:** menu button, tabs using all the room, Play, Export, panel button. No project name. The menu (File, Edit, View, Insert, Help) is hidden until the button or Alt is pressed, and takes the place of the tabs while it is open. File is open at once, and moving the pointer along the names opens the others. A press anywhere else closes it.
- **Tabs look like tabs:** they stand on the page below. The open one has the page's own background and rounded top corners; the others sit back on a darker strip with a thin line between them. Each has an icon for its kind, its name, and a close button that shows on hover and on the open tab. A dot replaces the close button while something is not saved. Middle click closes. Dragging reorders. Right click: Close, Close others, Open to the side, Copy path. Tabs that do not fit shrink to a readable width, then scroll, and a small button lists all open tabs. Where the system draws no title bar, the row can move the window and holds the window's own buttons.
- **Middle:** one page, or two side by side, each with its own tabs. Dragging a tab to the left or right edge splits.
- **Left:** the tools while a drawing is open, and the panel when a layout puts it there. Then the tools stand between the panel and the page.
- **Right, or left:** one panel with two tabs that never move: Files and Properties. Opening a file does not switch them. Selecting or drawing on the stage brings Properties forward once, never while typing. Without a stage in view there is no Properties tab, and the panel shows Files. A small button shows both, Files above and Properties below, with a line between them to drag. Each part scrolls by itself. Its border can be dragged, from 200 to 480 wide. `Ctrl+B` hides the panel. The tabs in the top row stand over the pages, not over a panel at the left.
- **Files:** the project's name is the heading; pressing it offers Open project, New project and Show in file manager. Folders have a chevron, right when closed and down when open, before their icon. The arrow keys move through the tree. Folders with more than 40 files start closed.
- **Timeline header:** the frame, then first, one back, play, one on, last and the loop switch, then the frame buttons. A narrow side hides the frame buttons; they stay in the Insert menu.
- **Footer:** thin and calm. Left: the path, Saved or Saving, a running export, the notes that are open or answered ("3 notes", a press opens the list), and later how many files changed from outside (755) and takes that wait (775). Right: facts, then buttons. A document shows its words, code the line and column too, a scene its size, frames, speed, seconds and selection, a picture its pixels and disk size, a map its size and the cell under the pointer, other files their disk size. Buttons: Captions (only for a scene that has them), Copy path, Open in another app, the console, and the number of problems. For the running game the facts are its step and how much of the time it uses. **The console and the problems open over the footer**, whatever is in front, one at a time; the upper edge can be dragged. What else is told for finding mistakes goes there too, never into a page. Mistakes in your own settings files are among the problems too, and open in a tab at their line. Focus mode hides all of it. A layout can hide the footer; the console and the problems still open.
- Few lines and few boxes. Areas are told apart by background first.

## Layouts

A layout is how the window is divided: where the panel stands and how wide it is, what it shows, one side or two, and the footer. Drawing, Code and Directing come with Strobe; the others are yours, in `layouts.yaml` (see `settings.md`).

- **View menu,** under a line: the layouts by name, nine at most, then **Save this layout**. The finder has all of them, as "Layout: Drawing".
- Picking one changes everything at once, and ends focus mode. No tab is closed: a layout with two sides moves the open tab to the right, or makes an empty right side when it is the only one; a layout with one side puts all tabs together.
- **Save this layout** asks for a name. A name that is there is written over, and the comments in the file stay.
- Dragging a border, hiding the panel or showing both parts changes only what is remembered, never a saved layout.

## Remembered

What Strobe only remembers lies in the state folder as YAML, not in the project and not in the app's hidden storage. It is written half a second after the last change and when Strobe quits. A file that cannot be read is as good as none, and nobody is told.

- `window.yaml`: the last project, the place of the window, and the layout as it is now.
- `projects/<name>-<number>.yaml`, one for each project: its tabs, sides, open and closed folders, the loop switch and the export folder. The number is made from the whole path, so two projects with one name have two files.
- What older versions kept in the app's storage is taken over the first time.

## What opens how

`kind` comes from the engine with each file.

| kind | files | view |
|---|---|---|
| doc | .md | the Markdown page |
| scene | scenes/*.scene.yaml | tools, stage, timeline |
| clip | library/*.clip.yaml | tools, stage, timeline |
| map | levels/*.map.yaml | the map editor — tools, layers, tiles and properties, see "Maps" — or its text |
| text, code | .txt .srt .json .ts .js .toml | code editor |
| table, tiles | .csv .tsv, levels/*.tiles.csv | rows and columns to look at, or its text to change it, until 380 |
| image | .png .jpg .webp .gif .svg | the picture on a middle grey, see "Pictures" |
| the running game | not a file | the tab **Play**, see below |
| the settings | not a file | the tab **Preferences**, see below |
| the list of notes | not a file | the tab **Notes**, see below |
| your own settings files | `mine:preferences.yaml` and the others, not `keys.yaml` | code editor |
| sound, music, font, video, model, other | | its name, its size, and "Open in another app"; kind other also has "Open as text" |

Folders and files starting with a dot are not listed, nor are the settings beside a sound or a song (`audio/jump.wav.yaml`). Names show their extension, except scenes and library items.

## Shared pieces

- `FileEntry = { path: string; kind: Kind }`, `Kind = "doc" | "scene" | "clip" | "text" | "code" | "table" | "map" | "tiles" | "image" | "sound" | "music" | "font" | "video" | "model" | "other"`. Sorted by path, folders are worked out from the path.
- The engine keeps several scenes open. `Studio.openScene(path)` makes one current and keeps its undo steps; `Studio.closeScene(path)` lets go of it. All other scene calls act on the current one, as before.
- `src/markdown.tsx` exports `MarkdownEditor(props: { text: string; onChange: (text: string) => void; onBlur?: () => void; onLink?: (name: string) => void; label?: string })`. A change of `text` from outside replaces the content and keeps the cursor as near as it can. It imports nothing from `studio.ts`.

## Writing

One Markdown editor, no Read and Write switch. Headings, bold, italic, code, lists, checkboxes, quotes, links, `[[links]]` and the callouts `[!must]` and `[!avoid]` look formatted as they are typed. The marks show only on the line with the cursor. The file's text is never rewritten by the display. The column is about 64 characters wide and centred. Ctrl+click follows a link.

Saving happens by itself. An edit from outside appears at once; when both sides changed, the page asks which to keep.

**Tables** are drawn as tables, in place of their lines. The file stays plain Markdown.

- **Look:** the head semibold on the color of a card, thin lines between the rows, none between the columns. Columns are as wide as their content, from 48 to 320 points. When they do not fit in the text column, long texts wrap; when even that is too wide, the table scrolls sideways by itself. It does not grow over the text column: nsh 0.11 keeps what stands between the lines of an editor as wide as its text.
- **A press on a cell** puts the cursor there, in the Markdown as it is written. Leaving it or Enter saves, Escape takes it back. Tab goes on and Shift+Tab back, Enter to the cell below; Tab in the last cell adds a row. A `|` is written as `\|`. Ctrl+click follows a link.
- **Undo:** each cell and each row or column is one step of the document. Ctrl+Z in a cell takes back what is typed there first, then the document's last step.
- **Only the line of the cell changes** in the file, and in it only the cell.
- **Right click:** Row above, Row below, Remove row, Column left, Column right, Remove column, Align left, Align middle, Align right, Copy as CSV, Show as text. Row above on the head makes a new head.
- **Show as text** shows its lines until the cursor leaves them. So does typing in them: a table made by hand becomes one when the cursor goes elsewhere. Select words in it that way to note them or copy them for AI.
- **The cursor** goes over a table with the arrow keys. Backspace and Delete beside one do nothing to it.
- **By hand:** after `| a | b |` and Enter, another Enter on the empty line adds the line of dashes and a first row, with the cursor in it.
- A table at the very start or end of a file leaves one empty row beside it, because nsh hides lines only under another. With the cursor in that row the table shows as text.
- What stands in a quote, a list or a code block stays as it is.

## Playing the game

Two kinds of playing, each with its own button. **Play in the top row** (Ctrl+Enter) always does the same, whatever is in front: it runs the scene as the game or film it is, every clip by its own clock, with its code, the mouse and the keys. While the Play tab is in front the button says Stop. **The button over the timeline** (Space) plays only the scene or clip on the stage, for looking at an animation.

- It starts from the scene that is open, else the one used last, else the first. Everything is saved first, since the game reads the project's files; when something cannot be saved, the usual question comes and the game does not start.
- There is one tab for it, **Play**. With two sides it opens beside the scene, else in front. Playing again starts the game anew in the same tab.
- The tab: a thin row (Start again, Pause or Go on, One step, Sound off or on, the scene's name, and a dots menu with **Forget saved values**, grey when there are none), and the game fitted into the room with the scene's background around it. A scene with nothing in it says so.
- Ctrl+Enter in the Play tab ends the game and goes back to the scene. Closing the tab or opening another project ends it too.
- Out of view it pauses, and goes on when it is back, unless it was paused by hand.
- **Keys.** The game has them from the start, and again after a press on it. Then every key is the game's, Escape, Tab and Space too, except those with Ctrl or Cmd. A press anywhere else gives the keys back to the window, and lets go of every key that is down. Keys are places on the keyboard, the same on every layout.
- **The wheel** over the game is the game's too. With Ctrl, which is also how Windows tells a pinch, it is not.
- **Code that cannot start** is told in place of the game: a row for each mistake with its file, its line and **Open**.
- **A mistake while it runs** stops the game. Over its lower edge stand the file and line, what is wrong, the line of code itself, and **Open**, **Go on** and **Start again**. Go on leaves out the call with the mistake, and the same place says nothing from then on. A loop without end is stopped after 2 seconds and told the same way. The other clips still finish the step in which it happened.
- Open puts the cursor at the line and column.
- What else goes wrong, such as a clip that cannot be read, stands over the lower edge too, but the game goes on without it.
- **The console** opens over the footer when the code writes its first line, unless it was closed by hand. Equal lines from the same place are one, with how often; the last 1,000 are kept. A press on the place at the right opens it. It can be read with any page in front. It is empty again with every start. Links show up there for now.
- **Sounds** of the game are heard. They stand still while the game does, at a mistake too, and end with it. The button for them changes the setting `sound.on`, which is for all of Strobe and stays.
- The tab is not remembered with the others: a game does not start by itself.

## Pictures

A picture opens as large as fits. A small one grows in whole steps (200 %, 300 % and so on), so that the pixels of a 16 by 16 drawing stay equal, sharp squares; an SVG grows freely. A large one shrinks until it fits, and follows the size of the window.

- **Closer and further:** Ctrl+wheel or a pinch, around the pointer. Ctrl+Plus and Ctrl+Minus, or the buttons at the lower right, go to the next of a list from 5 % to 6400 %.
- **Fit again:** Ctrl+0, or a press on the number between the two buttons. Ctrl+1 is the actual size.
- **Moving about** when it is larger than the room: drag it, or turn the wheel; with Shift sideways.
- Each picture keeps its place and size until the window is closed.

## Maps

A map opens as a map, all of it in view, drawn as a scene draws it. **Map** and **Text** at the upper right change between the map and its file. The page is `src/map.tsx`; the editor's state and commands are in `maps.rs` of `strobe-core`, and what it shows is worked out in `look.rs`.

The editor has the map's tools at the left, its layers and tiles below, and its properties at the right. Drawing, height and the layers change the file; **Save** writes it. The keys below are the map's own; the scene's keys are off while a map is in front.

- **Moving about:** drag with the middle button, or with Space held. The wheel or a pinch goes closer and further at the pointer. `0` shows all of it, Ctrl+1 its own size. Tiles made of pixels keep whole sizes when all of it is shown.
- **Tools**, at the left: `B` pencil, `R` box (Alt for the outline only), `N` line, `G` fill (Alt for all of this tile), `E` eraser, `I` pick (takes the tile and the layer; Alt with the pencil too), `M` select, `U` height (a press raises, Alt lowers, a drag makes level with the first cell), `H` pan. `Z` goes closer.
- **Layers**, `1` to `9` pick a layer. Double-press a name to rename it; drag a row to reorder it. The eye and the lock are saved with the file, as in the timeline. Layers that the file hides are hidden at first.
- **Tiles**, below: press a tile to take it, or search by name. Its dots menu opens the tile set. The stamps that are saved show after the tiles, under a small heading.
- **The stamp in hand:** with cells selected, Ctrl+C copies them and Ctrl+X cuts them into the stamp in hand. Ctrl+V takes it up so it follows the pointer, and each press puts it down. `,` and `.` turn it the two ways, Shift+H flips it, and Escape lets go of it. **Save as stamp**, under Edit, writes it to `levels/stamps/<name>.stamp.yaml`, a stamp of the map's own that can be used again.
- **Properties**, at the right: with nothing selected, the map's columns and rows and a Resize, the view (Square or Isometric, the tile's width and height, Step up, and presets) and which tile set file. With a cell selected, its tiles by layer, its height, and the tile's columns from the table.
- **Show**, over the map, lists the columns of the tile set that are not about pictures, in their order. Nothing is built in by name. One is shown at a time. Yes and no: *no* is red. Numbers: from clear to yellow, with the number on the cell when tiles are at least 28 points wide. Words: a color each, with a list at the upper left; more than eight share the last one.
- **From here**, in the same list: a press on a cell shows green where one can walk from there, and says how many cells. Another press asks again, Escape ends it.
- **What has no picture** is shown all the same: a tile as a flat cell in a color made from its name, with its first letters, and as a box when it is high. A place stands there as `levels/kinds.yaml` says for its kind, see-through and with its name, or as a flag. A scene and a game show none of this.
- **The file changes outside:** it is shown within a second, and the view, the eyes and what is shown stay.
- **A map with a mistake** opens as its text, with the mistake and its line above it. When a map that is open gets one, the last good one stays below that line.
- **Footer:** the size and the view, and for the cell under the pointer its column and row, its height, the tile of each layer and the objects on it.
- `strobe map picture` makes the same picture for agents, with the numbers of columns and rows along the edges.

## Exporting

Export in the top row, the File menu and the finder offer the same: this frame as a picture (PNG), or a video (MP4). Web and programs are added when they work. It exports the scene used last, also with a document in front.

A small dialog asks for the size (as drawn, HD, Full HD, 4K, or a width; Full HD to start with, or the width in `export.width`; a size equal to "as drawn" is left out), the frames of a video, and where to save. The place is filled in: a name that is still free, in the folder used last, or in the project at first. Change opens the system's own dialog.

The footer shows how far it is, with Cancel, and says Finishing while the file is closed. Work can go on meanwhile. Then it offers Show in file manager and Open. Quitting asks first, and waits until the half file is removed.

## Working with your own agent

Strobe has no terminal and no talk. It says what is meant, and starts what the person already uses.

- **Copy for AI** (Ctrl+Shift+C, under Edit, and in the right click menus of Files, the stage, the timeline, documents, code and the problems) copies one line: the project's full path, then what is in front and selected. "/home/me/my-film: scenes/title.scene.yaml, frame 13, layer Sky: "sun" (shape-4)". The footer says "Copied for AI" for two seconds.
- What it says: the selected shapes (five at most, "and 12 more"), frames, words with their lines (200 letters at most), files, a problem, the mistake in the Play tab, or else the open file and its frame. What was chosen last counts. It is made in `src/point.ts`, and `strobe window` gives the same as `pointed`.
- **Frames:** a press with Shift on a layer's frames chooses all from the current one to there. Going to another frame ends it. **Several files:** a press with Ctrl (Cmd) in Files.
- A right press on the stage selects what is under it, and on the timeline goes to that frame, unless it is in the chosen ones.
- **Open my agent**, under File, in the project's menu in Files and in the finder, starts `agent.run` in the person's terminal, in the project's folder. It goes on when Strobe quits. With nothing set it opens Preferences at that field. Agents cannot press it through `strobe window`.
- **Give this to your agent** (`src/hand-over.tsx`) is a plate with a text, Copy and Open my agent, for pages that need an agent.

## Notes

What the person wants different, at the place it is about. The files, `strobe notes` and how words are found again are in `agents.md`. Strobe never sends one.

- **Making one:** select words, right click or choose frames on the timeline, or have a frame in front, and take **Note** (Ctrl+Shift+M, under Insert, and in the right click menus). Hold **C** and drag on the stage for an area; C alone does nothing. A file has Note in its right click menu in Files.
- **The box** is 320 wide and stands at the right of its place, else at the left, below or above, and never over it while there is room. It shows what was said, by whom and when, and a field. Save on a note that is there opens it again. Several at one place: "1 of 3" with arrows. **Done** takes the mark away; the file stays. Escape closes the box and keeps what was typed until the app closes. Another page or frame closes it too.
- **The marks** are yellow: words have a thick line under them and a little light, frames a triangle in the ruler with a line to the last one, areas a thin outline on their frame. They are views of the window, so no render has them and no document changes. A press on a mark opens the box; of an area only the edge takes it.
- What has no place to show stands in a line at the top of the page: notes on the whole file, and those whose words or frames are gone, which it says.
- Frames that are put in or taken out in Strobe, or by `strobe change`, move the notes behind them when the scene is saved. Edits from outside do not.
- **The list** (Notes, under View) is a tab, `strobe:notes`, with all notes by file: Open, Answered or Done. While some are open, the plate for your agent is on top. A press goes to the place.
- `src/notes.ts` knows where the marks and the box are, and `src/notes.tsx` draws them. An answer from outside shows within two seconds.

## Preferences

Ctrl+, or Edit, Preferences opens a tab with every setting, in one calm column of at most 760. It is made from the list in `settings.rs`: a new entry is on the page by itself, and `src/preferences.tsx` names no single setting.

- **A tab that is not a file** has a key with a colon before its first `/`: `strobe:preferences`, or `mine:layouts.yaml` for one of your own settings files. `isFile` in `src/tabs.ts` tells them apart. They are remembered like other tabs, and can be open without a project.
- On top the search field, which has the cursor. It looks in names, sentences and commands, over all parts. At the left the parts, over the rows when there is little room. A part without a setting is not shown, except Connect an agent.
- **A row:** the sentence, what changes it, and where the value comes from when it is not the default. A change counts and is written at once, a drag when it is let go. A yellow dot says that it is changed; a press on it puts it back. A right press offers Put back, Copy its name and Open the file.
- **Mine | This project** stands on a row that both can have, while a project is open. It says which one is being changed. This project is dim until the project has a value of its own.
- **A mistake** stands over its row in the engine's words, with Open the file, which goes to the line. While a file cannot be read, its rows cannot be changed.
- **Layouts** can be used, renamed and removed; Strobe's own only used or put back.
- **Shortcuts:** the commands by menu. A press on the keys takes the next stroke, and nothing else hears it. Escape leaves, Backspace takes the keys away. Keys that another command has are asked about first, and then that one loses them. The list under Help leads here with Change….
- **Models:** each slot with what it is for, its entries, and a round mark at the usual one. Add offers a web address, ComfyUI and a program. A web address opens as a form; how to send, where the result is and later are folded. **Try it** sends one real request and says so before the first time. It shows the picture, plays the sound, or shows the error with Copy the answer. ComfyUI and a program are only checked. The page is `src/models.tsx`.
- **Keys:** names with where each is set, Replace and Remove. The field for a key shows dots and is empty after Enter. The file with the keys is never opened as text.
- **Connect an agent**, after Agents, is the only part without a setting: for each agent that `connect.rs` knows its command and its lines, each with Copy, and one for any other. Above them **Tell your agents about Strobe**: the agents that `skill.rs` finds on this computer, how the skill stands with each, and Install. One that somebody changed has Write over it. When `strobe` is not on the PATH, it says so and the lines have the whole path.
- **Something does not work? Copy what Strobe sees** ends General. Copy puts what `strobe doctor` says, seen from this window, on the clipboard. It sends nothing.
- `crates/strobe-core/src/window.json` is a copy of the window's commands, so that the engine knows them. `bin/test` compares the two and says how to copy it.

## Shortcuts

These are the keys that Strobe comes with. They can be changed under Preferences, or in `shortcuts.yaml`.

No function keys. `Ctrl` is `Cmd` on a Mac.

| Keys | Does |
|---|---|
| Ctrl+K | find a file or a command |
| Ctrl+, | preferences |
| Ctrl+B | the right panel |
| Ctrl+. | only the page or stage, and back |
| Ctrl+\ | split, or close the split |
| Ctrl+W, Ctrl+Shift+T | close the tab, open it again |
| Ctrl+Tab, Ctrl+Shift+Tab | next and previous tab |
| Ctrl+O | open a project |
| Ctrl+S | save now |
| Ctrl+Shift+E | export a video |
| Ctrl+Z, Ctrl+Shift+Z | undo, redo |
| Ctrl+Shift+C | copy for AI |
| Ctrl+Shift+M | a note on what is selected |
| C, held | drag on the stage to draw the area of a note |
| Ctrl+Plus, Ctrl+Minus | closer to a picture or a map, and further |
| 0 or Ctrl+0, Ctrl+1 | fit the picture or the map, its actual size |
| Over a map: B R N G E I M U H, Z | its tools — pencil, box, line, fill, eraser, pick, select, height, pan — and closer |
| Over a map: 1 to 9 | pick a layer |
| Over a map: Ctrl+C, Ctrl+X, Ctrl+V | copy, cut, and take the selection up as a stamp in hand |
| Over a map: , and . | turn the stamp in hand the two ways |
| Over a map: Shift+H | flip the stamp in hand |
| Ctrl+Enter | play, and stop |
| Space | play and stop the timeline on the stage; over a map, hold it to drag the map |
| K, Shift+K | keyframe, empty keyframe |
| . and , | more and fewer frames for the drawing |
| Left, Right | one frame back or on |
| Home, End | first and last frame |
| V R O L N | move, rectangle, ellipse, line, pencil |

Menus and the finder list only what works today.

Letters, Space, the arrow keys, Home, End, Delete and undo belong to the text while the cursor is in one. The other shortcuts always work. Alt opens the menu only when no text has the cursor, because nsh does not pass it on from a text.

## Decided while building step 1

- **One file, one tab.** A file is open in one of the two sides only. Opening it again brings it to the front. "Open to the side" moves it.
- **Split.** `Ctrl+\` moves the open tab to a new right side, or makes an empty right side when it is the only tab. Pressing it again puts all tabs together. A side that loses its last tab goes away.
- **One scene on the stage.** The engine draws one current scene. With a scene in front on both sides, the side used last has the stage; the other says that its scene waits and offers "Show it here". Undo steps stay with each scene. A document beside a scene always works.
- **Properties** are offered whenever the stage can be seen, also while writing beside it. **Play** plays the scene used last, or the first one, and stops when its scene goes out of view.
- **Closing and quitting** save first. A file that changed on both sides stays open and asks which version to keep; quitting then also offers "Quit without saving". The tab of a file that was removed from the folder closes by itself, unless it has unsaved changes.
- **Many files gone at once** (at least 5 and more than a third, or the whole folder): "41 files of this project are gone." with **Put them back** and **Leave it**. Until one is pressed, tabs stay open. While the folder is gone nothing is saved into it, and what was typed is saved when it is there again.
- **Numbers** in Properties can be dragged or pressed to type. A drag is applied when it is let go, so it is one undo step. Shift goes ten times as fast.
- **Files** has no Library beside it until there is a library.
- **Remembered** for each project: tabs, sides, open folders, the loop switch, and the export folder. The panel and how wide the sides are belong to the window. See Remembered above.
- **Settings** count within about a second of an edit from outside. A mistake in one of your own files is told once, with its line and **Open**, and goes when it is mended. `playback.*` is only how a project begins that nothing is remembered of.
- **Playing** in a loop starts the sound again each time round. With the loop off it plays once and stays on the last frame; Play then starts from the first.
- **Problems** are looked for after something was saved, every four seconds at most, and only while the footer can be seen. Pressing one opens the file, at its line when it is text.
- **Documents** show no line and column, because the Markdown page does not report its cursor.
- The first time a project opens it shows `docs/game-design.md` and the first scene. After that it remembers its tabs, sides and what was in front.
