# Text, fonts and boards

What steps 200 to 290 build. The pictures are `ui-mockup.html#font` and `#board`. Where they differ, this file wins. Clips, settings and pins are in `library.md`.

## Text is a shape

```json
{"id":"shape-4","kind":"text","x":440,"y":80,"w":400,"h":60,"text":"Score {score:,}","style":"Counter","fill":"#ef4444"}
```

- `text` is plain text; `\n` starts a new line. One shape has one look. Two looks are two shapes.
- `style` names one of the project's text styles. `letters` on the shape changes parts of it for this shape only: `"letters":{"size":32,"align":"center"}`.
- `fit`: left out, words wrap at the box's width. `line` never wraps, and the box follows the words from the side they are aligned to. `shrink` never wraps, and makes the letters smaller until they fit.
- `align` is `left`, `center` or `right`; `valign` is `top`, `middle` or `bottom`. Left out: `left` and `top`.
- Colour, outline with its line styles (`lines.md`), turn, opacity, blend, `tie`, `pin` and tweens work as on every shape. It can hold shapes inside, so letters can be filled with a picture.
- Text keeps being text in the file. It turns into outlines only when it is drawn.

**Flash's kinds of text:** static text has no `{ }` in it. Dynamic text has. Text the player types into is a clip that comes with game logic, not a kind of text.

**Typing on the stage.** Text is typed in place, with the cursor and the selection drawn on the stage at any zoom and turn, as in Flash. nsh passes typed characters, accents and input methods to a small view of ours that stands at the cursor (tried on Linux in December 2026; not on a Mac, on Windows or with a real input method); the engine places the cursor from the same layout that draws the letters. Only if step 230's trial fails is there a small field under the text.

## Text that changes

`{label}` is replaced while drawing. The name is looked up in this order:

1. a setting of the clip the text is in, as that instance fills it in;
2. a setting of the scene itself. A scene lists `{"name":"score","type":"number","value":0}` like a clip does; the value is what the editor shows, and game code changes it with `this.score = 10`;
3. a named value of the project's tables, such as `{LEVEL}`.

A clip does not see the settings of the scene: they are passed on with `tie`. Shapes of a scene can be tied to its settings as in a clip, and the editor draws, and lets you press, only what those ties show.

A name nobody knows is shown as it is written, and `strobe check` reports it. `{{` is a plain `{`. After a colon comes how to write a number: `{score:,}` 12,500; `{score:0000}` 0042; `{price:0.00}` 4.50; `{left:m:ss}` 1:05.

**Growing.** A clip can say `"grow":{"text":"label","across":24}`: it gets wider until that text and 24 units on each side fit. `down` does the same for height, for speech bubbles. The instance's own size is the smallest it gets, its pivot stays where it is, and pins place the rest. So one button serves every word and every language.

## Text styles

One file, `fonts/styles.yaml`, for the whole project:

```yaml
strobe: 1
styles:
  - {name: Title, font: fonts/Bounce.otf, size: 46, align: center}
  - {name: Counter, font: fonts/Bounce.otf, size: 20, sets: [numbers]}
  - name: Speech
    font: fonts/Inter.ttf
    size: 16
    weight: 500
    line: 1.4
    spacing: 0.2
    also: [fonts/NotoSansJP.otf]
```

- `line` is the line height as a part of the size (1.2). `spacing` is extra room between letters, in units. `weight` works on fonts that have a range of weights.
- `also` lists fonts to look in for characters the first one lacks. Strobe never takes a font from the computer: it would look different elsewhere.
- Changing a style changes every text that uses it.
- A new project has one style, `Text`, with Inter (Open Font License, 877 KB), so the text tool works at once.

## The same everywhere

`strobe-player` lays text out itself, from the font files in the project, with `parley` (shaping, line breaks, right to left). The editor, videos and the web run the same code and get the same outlines. Nothing is snapped to pixels, so moving text does not wobble.

Many fonts put a letter together from parts that lie over each other. A line around such a letter goes around all of it (`merge.rs`).

Tried in December 2026: 1,000 short texts are laid out in about 0.3 s without optimisation, and results are kept. In WebAssembly this is about 600 KB compressed, four times the rest of the player (148 KB). That is the price of real text. So there are two web players, and publishing takes the one with text only when some text changes while the game runs; other text is laid out when publishing (`publish.md`).

## Fonts

- Files in `fonts/`: `.ttf` and `.otf`. A `.woff2` is unpacked to one of these when it is brought in. Scenes and styles name files, not families.
- **The view:** a line of your own words, large; then 32, 20 and 13; then every character the font has. Drawn by our engine, not by the system. At the right the styles that use it.
- **Missing characters:** the text shows an empty box where the font has nothing. Properties says which characters, and offers to add another font to the style. `strobe check` lists them for the whole project.

**In exports** each font keeps only what is needed:

- every character in text that does not change;
- every character of the values that dynamic text is given anywhere in the project;
- for text that can change: the style's `sets` and `chars`. Sets: `numbers`, `basic` (the characters of an English keyboard), `latin` (western and central Europe), `greek`, `cyrillic`. Without either, `basic`.

The smaller font must give **exactly** the same layout, and that is checked for each pair of kept characters. This matters: a common subsetting crate silently lost the kerning of a popular font in our trial. The way that passed empties the outlines nobody needs and leaves the rest of the font alone: 880 KB became 157 KB compressed.

## Boards

One kind of file, `boards/story.board.yaml`, for storyboards, screens, character sheets and loose sketches. It **is** a scene file with one drawing per layer and a `board` part, so every shape, tool, group, clip, text and undo step works on it without new code.

```json
{
"strobe": 1, "name": "Story", "size": [1280, 720], "fps": 24, "length": 1,
"board": {
  "frames": [
    {"id":"shot-1","kind":"shot","name":"The ball hangs","x":0,"y":0,"w":1280,"h":720,"seconds":2,"note":"It hangs in the air."},
    {"id":"shot-2","kind":"shot","guess":true,"name":"It hits the ground","x":1400,"y":0,"w":1280,"h":720,"seconds":0.3,"sounds":[{"src":"audio/bounce.wav"}]},
    {"id":"title","kind":"screen","name":"Title","x":0,"y":1000,"w":1280,"h":720,"fill":"#fde7c3"}],
  "arrows": [{"id":"arrow-1","from":"title","at":"playButton","to":"gameplay","text":"Press Play"}]},
"layers": [ … ]
}
```

- **The page has no edge.** Moving and zooming work as on the stage: wheel, Ctrl and wheel, a pinch, the Pan tool (H) or the middle button. Space plays the shots. Drawing works anywhere at once.
- `size` is the game's screen, and the size of a new frame.
- **Frames are drawn at real size.** One unit on a board is one unit in the game, so a button that is 260 wide there is 260 wide. Zoomed out, names and handles stay readable.
- **What is in a frame is worked out, not stored:** a shape belongs to the frame its middle is on. Drawing over an edge is fine. Moving a frame takes along what is in it.
- **Kinds:** `shot`, `screen`, `character`, `sketch`. A new frame's kind is a guess, marked `"guess": true` and shown as "Shot (guessed)". An agent may correct a guess. Once a person picks a kind the mark is gone, and agents leave it alone.
- **Shots** play in the order of the list, which is their reading order when they are made. `seconds` is how long; without it, 2.
- **Notes:** `note` belongs to a frame and shows under it. Free notes are text shapes.
- **Arrows** go from a frame, or from something in it by its `name` (`at`), to another frame, with words on them. They follow when things move.
- **Play the shots:** a rough film in the same view: one shot after the other, cut at its frame, with its sounds. Clips in it play.
- **Layers:** a new board has Notes, Characters, Things and Background.
- **From a script:** a frame can hold the passage it came from (`script`), and what an agent drew on it (`made`). See `script-to-boards.md`.
- Nothing starts an agent, here or anywhere in Strobe. **Make scenes** belongs to step 780.

Ids of frames are stable: takes and comments point at `boards/story.board.yaml#shot-2`.

## Left out for now

Several looks in one text, text along a path, vertical text, coloured emoji, text input, comments on boards, video on boards.
