# Plan: Strobe, an IDE for directing AI to make animations and games

Status: the first version works. You can write documents, draw shapes, set start and end frames, tween, play and save. The Ultimate Showdown is imported and plays with its music. Next is the one-file web export.

## The idea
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

## References
- Drop in images, sounds, music, video or links, with a note on what to take from each: "this palette", "this walk", "this mood".
- Attach a reference to the whole project, a character, a scene or one asset. Agents get only the ones that apply.
- References guide generation and are never exported with the game. Each generated asset remembers its references and prompt, so it can be redone.

## Editors
- **Text:** a Markdown editor with formatted and source views, Obsidian vault support, links, callouts, folder pages, search, live tables, version history. Also opens TypeScript, JSON and CSV.
- **Vector and pixel art:** pen, brush, fill, shapes, layers; fixed palettes and whole-pixel movement for pixel art. Raster painting follows.
- **Animation:** draw the start and end frames, then choose how the middle is made: tweened by the app, or drawn by AI as new frames. Also onion skin, holds and frame by frame.
- **Music and MIDI:** mood blocks along the timeline; piano roll with tracks, instruments, tempo and note strength; humming to notes; import and export.
- **Sound effects:** describe or imitate, pick a take, attach it to an event.
- **Dialogue and lip sync:** voice recording to mouth shapes, which you can correct.
- **Levels:** Tiled-style map editor. AI can generate a level from a description, or fill in a selected area.
- **Mechanics:** When / If / Then rule cards, written by you or AI, with live sliders and a test room.
- **Data:** sheets with formulas.
- **Video:** background or cutscene, motion reference, or cut into sprite frames.

## Testing generated levels and mechanics
- Press Play on any level or rule by itself, without starting the whole game.
- An automatic player checks that a level can be finished and reports where it got stuck.

## File formats (a project is a plain folder)
- Prose: Markdown. Lists and stats: CSV. Scenes and animation: compact JSON. Levels: text grid with a legend, plus an object list.
- Music: MIDI. Art: SVG and PNG. Game logic: TypeScript.
- People never need to see these files. Agents get short summaries first.

## Game design doc
- One Markdown overview: pitch, story, core loop, mission list, links to everything else.
- One page per mission, character and mechanic, with a state: planned, in progress, playable, approved.

## Agents
- One set of commands behind both a **CLI** and an **MCP server**.
- **Agent tabs in the footer:** each shows its task and state, and opens to a chat.
- In-app agents connect through the Agent Client Protocol where they support it.
- Each agent's changes arrive as one reviewable, undoable step. Two agents cannot silently overwrite the same item.
- Swappable slots for agent, image, cut-out, video, music and sound models, local or hosted.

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
0. **Tests:** paper test and nsh test, done.
1. **First version:** open a project folder, edit Markdown, draw vector shapes, set start and end frames, tween, play, save. Done.
2. **Ultimate Showdown:** import the SWF as an editable project, with its music, then improve it. It tests gradients, morphs, sound, long timelines and speed. It stays in its own folder, outside the public repo. Imported, cleaned up and rendered.
3. **One-file web export,** proven with that animation, then a native player.
4. **Old .fla import,** then pixel art and drawn frames.
5. **Agents:** CLI and MCP, footer tabs, references, artboards, approval.
6. **Directed animation:** MIDI, sound, lip sync, video, review.
7. **Interactive animation:** buttons, choices, touch, screen-size layouts.
8. **Games:** levels, rule cards, data, saves, automatic player, one old Flash game recreated.

## Main risks
- This is a very large app. Each step must be usable alone before the next begins.
- Splitting AI-drawn art into clean parts, and AI-drawn in-between frames, are untested.
- Near-4K playback misses 60 frames per second on this machine. Sound does not use nsh: Strobe has its own player in Rust with the file readers built in, so nothing has to be installed. It is tested on Linux only.
- nsh's code editor hides words when it wraps lines on Linux, so Markdown uses a plain text field for now.
- Old .fla import may lose filters and bitmap fills. ActionScript has to be rewritten.

## Still open
1. The .fla files.
