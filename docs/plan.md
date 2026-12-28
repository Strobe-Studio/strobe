# Plan: Strobe, Flash for the AI era

An AI-native creative environment where anyone can create animations, cartoons, interactive websites, games, and experiences through a combination of natural language and traditional visual editing.

Status: the first version works. You can write documents, draw shapes, set start and end frames, tween, play and save. The Ultimate Showdown is imported and plays with its music. Next is the new window.

## The idea
- **Anyone can use it.** Say what you want, or draw it yourself, and go from one to the other at any time.
- You are the director. Docs, boards, timing, sound sketches, rules and data are **direction**; the agent turns them into the **result**.
- Everything can be made by hand, by AI, or by AI and then fixed by hand. Any item can be marked **Use as is**.
- New app, 2D only, no AniCraft code. Finished projects run on phone, tablet and desktop; the editor is desktop only.
- **The Flash look is the default:** vector shapes, clean outlines, flat colors and gradients, tweens and shape morphs, sharp at any size. Pixel art and painting are extra choices.

## The phases of a project
1. **Direction:** game design doc, story, art style, references, rough sketches.
2. **Artboards:** AI or a person draws each character's angles, poses, faces and mouths. You approve or redo each one.
3. **Cast:** approved art is split into reusable parts with joints, or kept as drawn frames.
4. **Storyboard and timing:** shots, camera, dialogue, melody sketch.
5. **Animate:** the agent moves the approved parts, watches its own result and fixes mistakes.
6. **Review and share:** comment, compare versions, export.

## The window
- Mockup: `docs/design/ui-mockup.html`.
- One row of tabs on top, one panel on the right. The left side is empty unless a drawing is open, when it holds the tools. The menu is hidden behind a button.
- **The open file picks the view.** Text opens a page, an SVG or scene opens the vector tools, a PNG opens the pixel tools. The View menu can override this.
- **Right panel, like Flash:** Properties on top, with numbers you drag to change. Files and Library share the space below. The Library has a preview, kinds and use counts. Layers live in the timeline.
- No chat and no agent tabs: people bring the agent they already use, and see its work appear in the window.
- Shortcuts never use function keys.

## Boards
- One kind of file for storyboards, game screens, character sheets and loose sketches. Drawing works anywhere on it, with no need to open a frame first.
- The agent guesses what each frame is and writes it as a visible label. The user can correct it.
- Arrows show what leads where. Shots have a length and can be played as a rough film.

## Grids and maps
- Square, isometric and free grids with snapping and Affinity-style planes, part of the vector tools.
- A tile map editor, square or isometric, comes before the first Flash game, because that game is isometric and tile-based.
- Map making for players inside finished games is not planned.
- Details: `docs/design/maps.md`.

## Library
- Any clip can have settings that each instance fills in, such as a button's label. Buttons are clips and hold code. Details: `docs/design/library.md`.
- Movie clips with their own timeline, graphics, buttons, bitmaps, sounds, music and fonts.
- Each drawing is marked Reference (only shows what is meant), Rough (an agent redraws it) or Final (agents leave it alone).
- Fonts are files in the project. Text uses named styles, and exports include only the characters needed.

## How AI results are handled
- Agents start only when asked, never because a board changed.
- They make rough timing first, then final art after approval. One shot is finished before the rest begin.
- Results are **takes**, kept in a hidden `.strobe/takes` folder and compared beside the sketch. Nothing in the project changes until a take is kept.
- A kept take goes to its normal place in `scenes` or `library` and is edited like anything else. There is no separate generated folder.
- Each result remembers the shot, note and references it came from. If the shot changes later, the scene is marked out of date.
- Hand edits are recorded. A redo makes a new take that keeps them, unless the user says otherwise.

## Guides for agents
- Every new project gets an `AGENTS.md` with the folder rules, and skills in `.agents/skills`, with matching files so Claude Code finds them too.
- Skills cover: folder layout, boards to scenes, drawing in the project's style, clips, sound and music, levels, and checking its own work.
- A `strobe check` command finds misplaced files and broken links, so the layout does not depend on the agent remembering it.

## References
- A video can be a guide layer under the drawing, in step with the timeline. The agent takes poses and timing from it. It is never exported.
- Drop in images, sounds, music, video or links, with a note on what to take from each: "this palette", "this walk", "this mood".
- Attach a reference to the whole project, a character, a scene or one asset. Agents get only the ones that apply.
- References guide generation and are never exported with the game. Each generated asset remembers its references and prompt, so it can be redone.

## Editors
- **Text:** one Markdown editor that formats as you type, with no Read and Write switch, Obsidian vault support, links, callouts, folder pages, search, live tables, version history. Also opens TypeScript, JSON and CSV.
- **Vector and pixel art:** pen, brush, fill, shapes, layers; fixed palettes and whole-pixel movement for pixel art. Raster painting follows.
- **Animation:** draw the start and end frames, then choose how the middle is made: tweened by the app, or drawn by AI as new frames. Also onion skin, holds and frame by frame.
- **Music and MIDI:** mood blocks along the timeline; piano roll with tracks, instruments, tempo and note strength; humming to notes; import and export.
- **Sound effects:** play, loop, trim, fade, volume and pitch, without changing the original file. Describe or imitate a sound, pick a take, attach it to an event.
- **Dialogue and lip sync:** voice recording to mouth shapes, which you can correct.
- **Levels:** Tiled-style map editor. AI can generate a level from a description, or fill in a selected area.
- **Mechanics:** When / If / Then rule cards, written by you or AI, with live sliders and a test room.
- **Data:** sheets with formulas.
- **Video:** background or cutscene, motion reference, or cut into sprite frames.

## Testing generated levels and mechanics
- Press Play on any level or rule by itself, without starting the whole game.
- An automatic player checks that a level can be finished and reports where it got stuck.

## File formats (a project is a plain folder)
- Prose: Markdown. Lists and stats: CSV. Scenes and animation: YAML, one line for each shape. Levels: text grid with a legend, plus an object list.
- Music: MIDI. Art: SVG and PNG. Game logic: TypeScript.
- People never need to see these files. Agents get short summaries first.

## Game design doc
- One Markdown overview: pitch, story, core loop, mission list, links to everything else.
- One page per mission, character and mechanic, with a state: planned, in progress, playable, approved.

## Agents
- One set of commands behind both a **CLI** and an **MCP server**.
- **Bring your own agent.** Strobe has no chat. Any agent that can run a command or speaks MCP can do everything the window can, and none is favoured. `strobe skill install` tells the agents on a computer about Strobe.
- **Pointing instead of explaining:** an agent can ask what is open and selected. **Copy for AI** copies the same for pasting, **notes** are pinned to a place and answered there, and **Open my agent** starts your own command in your own terminal.
- **History:** what an agent changes or deletes can be put back, even a whole project.
- Agents inside Strobe are put aside, not ruled out (`docs/design/agents-inside.md`).
- Swappable slots for image, cut-out, video, music and sound models, local or hosted.

## Export
- **One file, like a SWF:** the whole game (art, sound, levels, logic) packs into a single `game.strobe`. A page adds one script, `strobe.js`, and a `<strobe-player src="game.strobe">` tag. The game embeds itself there. The script also turns a plain marked element into a player, so it works on sites that strip custom tags.
- **One .html file:** player and game together. Opens by double-click, with no internet or server.
- **Native apps:** Windows, Mac and Linux programs that play offline, made from the same Rust player with no browser inside. Phones later.
- **Video:** MP4 and GIF.
- The player is ready before sound and assets grow, so a small game stays a small download.
- A `game.strobe` made today must keep playing in later players. The file carries its format version.

## Technical direction
- **Window:** nsh, version pinned, using its own desktop backends. TSX describes the window only.
- **Engine:** all Rust. The player is a separate crate compiled to WebAssembly for the web and directly for native apps. Animations are pure data.
- **Game logic:** always TypeScript, behind a small fixed interface. The web runs it in the browser; native apps carry a small JavaScript engine for it.
- **Licence:** AGPL-3.0 for the editor. Apache-2.0 for the player, because it ships inside people's games. Games made with Strobe belong to their makers.

## Build order
**Before that, settings and outside agents:** YAML files for all settings, a Preferences page, and one list of commands behind the shell, MCP and the open window (plans 062 to 069). Then a skill for the agents on your computer, history, Copy for AI, notes and `strobe doctor` (071 to 076).

**First goal: a playable first game inside Strobe,** an old isometric Flash game with its missions, modes, soldier setup and experience. After the clips, only what that game needs is built, in the shortest order: code, maps, the Flash import, Play in the window. The steps below then fill in the rest.

0. **Tests:** paper test and nsh test, done.
1. **First version:** open a project folder, edit Markdown, draw vector shapes, set start and end frames, tween, play, save. Done.
2. **Ultimate Showdown:** import the SWF as an editable project, with its music, then improve it. It tests gradients, morphs, sound, long timelines and speed. It stays in its own folder, outside the public repo. Imported, cleaned up and rendered.
3. **New window:** file tree, tabs, splits, Markdown editor, hidden menu, new shortcuts. Next.
4. **Library, movie clips and vector tools,** with the Flash-style right panel.5. **Text, fonts and boards.** Text is typed directly on the stage.
6. **Sound view, then tables.**
7. **Publish:** one-file web export, proven with the Showdown, then a native player.
8. **Game logic, tile maps,** then one old isometric Flash game as a test. Only a base is brought over: art, clips, sounds, main rules and a few levels. An agent then remasters and remixes it.
9. **Pixel tools.**
10. **Working with agents, the rest:** before and after, takes, scenes from a board, references, video guides. Then the AI remake of the Showdown.
11. **Directed animation:** MIDI editor, lip sync, AI video.
12. **Larger games:** levels, rule cards, saves, automatic player.

## Main risks
- This is a very large app. Each step must be usable alone before the next begins.
- Splitting AI-drawn art into clean parts, and AI-drawn in-between frames, are untested.
- Near-4K playback misses 60 frames per second on this machine. Sound does not use nsh: Strobe has its own player in Rust with the file readers built in, so nothing has to be installed. It is tested on Linux only.
- nsh's code editor hides words when it wraps lines on Linux, so Markdown uses a plain text field for now.
- Old .fla import may lose filters and bitmap fills. ActionScript has to be rewritten.

## Still open
1. The .fla files.
