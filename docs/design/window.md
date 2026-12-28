# The window

The picture is `ui-mockup.html` (open it in a browser and click around). Where the two differ, this file wins. The mockup shows later steps too; "Now" below is what step 1 builds.

## Layout

- **Top row:** menu button, tabs using all the room, Play with a small arrow beside it, Export, panel button. No project name. The menu (File, Edit, View, Insert, Help) is hidden until the button or Alt is pressed, and takes the place of the tabs while it is open.
- **Tabs look like tabs:** they stand on the page below. The open one has the page's own background and rounded top corners; the others sit back on a darker strip with a thin line between them. Each has an icon for its kind, its name, and a close button that shows on hover and on the open tab. A dot replaces the close button while something is not saved. Middle click closes. Dragging reorders. Right click: Close, Close others, Open to the side, Copy path. Tabs that do not fit shrink to a readable width, then scroll, and a small button lists all open tabs. Where the system draws no title bar, the row can move the window and holds the window's own buttons.
- **Middle:** one page, or two side by side, each with its own tabs. Dragging a tab to the left or right edge splits.
- **Left:** nothing, except the tools while a drawing is open.
- **Right:** one panel with two tabs that never move: Files and Properties. Opening a file does not switch them. Selecting or drawing on the stage brings Properties forward once, never while typing. Without a stage in view there is no Properties tab, and the panel shows Files. A small button shows both, Files above and Properties below, with a line between them to drag. Each part scrolls by itself. `Ctrl+B` hides the panel.
- **Files:** the project's name is the heading; pressing it offers Open project, New project and Show in file manager. Folders have a chevron, right when closed and down when open, before their icon. The arrow keys move through the tree. Folders with more than 40 files start closed.
- **Timeline header:** the frame, then first, one back, play, one on, last and the loop switch, then the frame buttons. A narrow side hides the frame buttons; they stay in the Insert menu.
- **Footer:** thin and calm. Left: the path, Saved or Saving, a running export, and later how many files changed from outside (755), notes (074) and takes that wait (775). Right: facts, then buttons. A document shows its words, code the line and column too, a scene its size, frames, speed, seconds and selection, a picture its pixels and disk size, other files their disk size. Buttons: Captions (only for a scene that has them), Copy path, Open in another app, and the number of problems, which opens a list; pressing a problem opens its file. Focus mode hides the footer.
- Few lines and few boxes. Areas are told apart by background first.

## What opens how

`kind` comes from the engine with each file.

| kind | files | view |
|---|---|---|
| doc | .md | the Markdown page |
| scene | scenes/*.scene.yaml | tools, stage, timeline |
| clip | library/*.clip.yaml | tools, stage, timeline |
| text, code | .txt .srt .json .ts .js .toml | code editor |
| table | .csv .tsv | code editor for now |
| image | .png .jpg .webp .gif .svg | the picture, fitted, on a middle grey, for now |
| the running game | not a file | the tab **Play**, see below |
| sound, music, font, video, model, other | | its name, its size, and "Open in another app"; kind other also has "Open as text" |

Folders and files starting with a dot are not listed. Names show their extension, except scenes and library items.

## Shared pieces

- `FileEntry = { path: string; kind: Kind }`, `Kind = "doc" | "scene" | "clip" | "text" | "code" | "table" | "image" | "sound" | "music" | "font" | "video" | "model" | "other"`. Sorted by path, folders are worked out from the path.
- The engine keeps several scenes open. `Studio.openScene(path)` makes one current and keeps its undo steps; `Studio.closeScene(path)` lets go of it. All other scene calls act on the current one, as before.
- `src/markdown.tsx` exports `MarkdownEditor(props: { text: string; onChange: (text: string) => void; onBlur?: () => void; onLink?: (name: string) => void; label?: string })`. A change of `text` from outside replaces the content and keeps the cursor as near as it can. It imports nothing from `studio.ts`.

## Writing

One Markdown editor, no Read and Write switch. Headings, bold, italic, code, lists, checkboxes, quotes, links, `[[links]]` and the callouts `[!must]` and `[!avoid]` look formatted as they are typed. The marks show only on the line with the cursor. The file's text is never rewritten by the display. The column is about 64 characters wide and centred. Ctrl+click follows a link.

Saving happens by itself. An edit from outside appears at once; when both sides changed, the page asks which to keep.

## Playing the game

Two kinds of playing. **Space** and the Play button run the timeline on the stage, for looking at an animation. **Ctrl+Enter**, **Play the game** in the View menu and under the small arrow beside Play run the scene as a game: every clip by its own clock, with its code, the mouse and the keys.

- It starts from the scene that is open, else the one used last, else the first. Everything is saved first, since the game reads the project's files; when something cannot be saved, the usual question comes and the game does not start.
- There is one tab for it, **Play**. With two sides it opens beside the scene, else in front. Playing again starts the game anew in the same tab.
- The tab: a thin row (Start again, Pause or Go on, One step, the scene's name), the game fitted into the room with the scene's background around it, and one quiet row with the console, "Ctrl+Enter goes back." and Clear.
- Ctrl+Enter in the Play tab ends the game and goes back to the scene. Closing the tab or opening another project ends it too.
- Out of view it pauses, and goes on when it is back, unless it was paused by hand.
- **Keys.** The game has them from the start, and again after a press on it. Then every key is the game's, Escape, Tab and Space too, except those with Ctrl or Cmd. A press anywhere else gives the keys back to the window, and lets go of every key that is down. Keys are places on the keyboard, the same on every layout.
- **The wheel** over the game is the game's too. With Ctrl, which is also how Windows tells a pinch, it is not.
- **Code that cannot start** is told in place of the game: a row for each mistake with its file, its line and **Open**.
- **A mistake while it runs** stops the game. Over its lower edge stand the file and line, what is wrong, the line of code itself, and **Open**, **Go on** and **Start again**. Go on leaves out the call with the mistake, and the same place says nothing from then on. A loop without end is stopped after 2 seconds and told the same way. The other clips still finish the step in which it happened.
- Open puts the cursor at the line and column.
- What else goes wrong, such as a clip that cannot be read, stands over the lower edge too, but the game goes on without it.
- **The console** is folded until the code writes something. Equal lines from the same place are one, with how often; the last 1,000 are kept. A press on the place at the right opens it. It is empty again with every start. Links show up there for now, and sounds are not played yet.
- The tab is not remembered with the others: a game does not start by itself.

## Exporting

Export in the top row, the File menu and the finder offer the same: this frame as a picture (PNG), or a video (MP4). Web and programs are added when they work. It exports the scene used last, also with a document in front.

A small dialog asks for the size (as drawn, HD, Full HD, 4K, or a width; Full HD to start with; a size equal to "as drawn" is left out), the frames of a video, and where to save. The place is filled in: a name that is still free, in the folder used last, or in the project at first. Change opens the system's own dialog.

The footer shows how far it is, with Cancel, and says Finishing while the file is closed. Work can go on meanwhile. Then it offers Show in file manager and Open. Quitting asks first, and waits until the half file is removed.

## Shortcuts

No function keys. `Ctrl` is `Cmd` on a Mac.

| Keys | Does |
|---|---|
| Ctrl+K | find a file or a command |
| Ctrl+B | the right panel |
| Ctrl+. | only the page or stage, and back |
| Ctrl+\ | split, or close the split |
| Ctrl+W, Ctrl+Shift+T | close the tab, open it again |
| Ctrl+Tab, Ctrl+Shift+Tab | next and previous tab |
| Ctrl+O | open a project |
| Ctrl+S | save now |
| Ctrl+Shift+E | export a video |
| Ctrl+Z, Ctrl+Shift+Z | undo, redo |
| Ctrl+Enter | play the game, and back to the scene |
| Space | play and stop the timeline |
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
- **Numbers** in Properties can be dragged or pressed to type. A drag is applied when it is let go, so it is one undo step. Shift goes ten times as fast.
- **Files** has no Library beside it until there is a library.
- **Remembered per project:** tabs, sides, open folders, one panel or both and where the line is, the loop switch, and the export folder.
- **Playing** in a loop starts the sound again each time round. With the loop off it plays once and stays on the last frame; Play then starts from the first.
- **Problems** are looked for after something was saved, every four seconds at most, and only while the footer can be seen. Pressing one opens the file but does not go to the line yet.
- **Documents** show no line and column, because the Markdown page does not report its cursor.
- The first time a project opens it shows `docs/game-design.md` and the first scene. After that it remembers its tabs, sides and what was in front.
