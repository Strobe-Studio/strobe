# Drawing commands for boards
<!-- dangle: depends=292 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

An agent can draw a rough storyboard or a menu screen with a few commands, and a person can edit all of it: named layers, named groups, clips for what is used twice, a character with poses. It carries out "Drawn so that you can edit it" and "What you drew stays" in `docs/design/script-to-boards.md`.

Files: `crates/strobe-player/src/format.rs` (`Frame.made`); `crates/strobe-core/src/boards.rs`, new `draw.rs`, new `figure.rs`, `editor.rs` (`EXAMPLES`), `project.rs`, new `tests/draw.rs`; `crates/strobe-cli/src/tools.rs`; `src/board.tsx`, `src/layers.tsx`, `src/properties.tsx`; the template's `boards` and `drawing` skills; new `Draw.test.tsx`.

## Layers

New boards have the layers Notes, Characters, Things, Background, front to back (260 makes them). A command that names one that is not there makes it at its place in that order. The board page has no timeline, so it gets a small list **Layers** in the right panel: name, eye, lock, the chosen one marked, from the pieces of 183. Drawing by hand goes on the chosen layer, at first Things.

## Commands

All run through `strobe change <board>`, are one undo step each, and have a line in `EXAMPLES`.

**`draw`** puts things into a frame, in the frame's own coordinates:

```json
{"do":"draw","frame":"shot-1","layer":"Characters","name":"robot","shapes":[
  {"kind":"rect","name":"body","x":600,"y":300,"w":120,"h":90,"round":12},
  {"kind":"ellipse","name":"head","x":620,"y":230,"w":80,"h":70},
  {"kind":"path","name":"antenna","points":[[660,230],[670,190]]}]}
```

- With `name` the shapes become a group of that name; without, each stands by itself and needs its own name.
- What a shape leaves out comes from the frame's look: `stroke` the outline color of the art style (else `#22252b`), its width, `line` `{"style":"pencil"}` while the board is marked rough, no fill. So a rough drawing needs few words.
- `points` of a path may be given in the frame's coordinates without a box; the box is worked out.
- Ids are made here. Names must be new in the frame; else "shot-1 already has a robot. Use redraw, or another name."
- A shape outside the frame is an error that names it, unless `"over": true`.
- `instance` places a clip: `{"kind":"clip","src":"library/Button.clip.json","name":"playButton","x":500,"y":480,"w":280,"h":72,"set":{"label":"Play"}}`.

**`redraw`** `{"do":"redraw","frame":"shot-1"}`, or with `"names":["boy"]`: takes away what an agent drew and nobody changed, and answers what stayed: "Kept: robot, a person changed it." Then `draw` again. See "What stays".

**`figure`** gives a rough person or creature:

```json
{"do":"figure","frame":"shot-1","clip":"Boy","name":"boy","at":[640,620],"height":320,"pose":"point","faces":"left"}
```

- `library/Boy.clip.json` is made when it is not there: a layer "Figure" with one key for each pose and a **label** with the pose's name. In each key a group "figure" with the groups head, body, leftArm, rightArm, leftLeg, rightLeg; arms and legs hold upper, lower and hand or foot. Each has its `pivot` at its joint, so turning it moves the limb. About 14 shapes, lines and ellipses, marked rough.
- The frame gets an instance, `play: "hold"`, `first` at the label, its feet at `at`, flipped for `faces`.
- Poses: `stand walk run sit crouch point wave fall lie`. `"build":"child" | "adult" | "round" | "robot"` changes the proportions.
- **Own poses:** `"pose":"reach","like":"stand","turn":{"leftArm":-110,"leftArm.lower":-20,"head":10}` adds a key with a new label. Angles in degrees, from `like`.
- The figure is a start, not art. Ids of the parts are the same in every key.

**`pose`** `{"do":"pose","id":"shape-9","pose":"wave"}` changes the label an instance shows.

## Changing a pose by hand

Properties of an instance with labels, held on one frame, has the menu of labels already (110). Add there **New pose from this…**: copies the key at the end of the clip under a new label, sets this instance to it, and opens the clip on that frame. So one shot changes and the others stay. A plain edit in the clip changes every shot with that pose, and the box where the clip opens says so: "6 frames on boards show this pose."

## Starter clips

`{"do":"starter","clip":"Button"}` writes a clip into `library/` when it is not there: **Button** (settings `label` and `color`, background and words pinned, labels `up over down`, `grow` with the words), **Panel** (pinned frame and title), **Bar** (setting `part`, 0 to 1, for health). They use the project's text styles and colors. An existing file is never touched.

## One color everywhere

Text styles are shared already (`fonts/styles.json`). Colors are plain codes in each file, so a change of the art style needs a command: `strobe recolor '#ef4444' '#dc2626'` changes that fill, outline, stop and tint in all boards, scenes, clips and brushes, and in `docs/art-style.md`; `--in boards` only there. Without `--write` it only counts: "31 places in 6 files." It writes with the stamps, keeps a color's transparency, and leaves drawings marked Final alone and names them. `made` is renewed for shapes that were still the agent's. Tool `recolor` in `TOOLS`. In the window: Edit menu, **Change a color everywhere…**, with two swatches and the count.

## What stays

`Frame.made: BTreeMap<String, String>`: for each top shape an agent put in, its id and a hash (16 hexadecimal digits) of its text in the file, with its place counted from the frame's corner, so moving a frame changes nothing. `draw` and `figure` write it. The window's commands never do, so a changed, moved or recolored shape no longer fits its hash and belongs to the person from then on. Shapes without an entry are the person's. `copy_frame` keeps entries for the new ids. For clips the hash is of the instance only; a changed clip file is a person's or an agent's own matter, and `figure` never changes a pose that is there.

`redraw` and `draw` refuse frames whose drawing is marked Final (185): "shot-1 is final. Ask before changing it."

The guard is for `draw`, `redraw` and `figure`. In `strobe change` on a board, `delete` and `place` on a person's shape answer with a line "This was drawn by a person", and the skill says to leave such things alone.

## The skill

In `boards`, a part "Drawing a storyboard" of about 40 lines with one shot and one screen to copy: the layers; characters with `figure`, things with `draw`; the size of what matters first, then the background in 3 to 8 lines; notes and arrows for movement on the layer Notes; the same thing has the same name in every shot; colors only from the art style; screens with Button and pins and real text; `strobe picture` after each frame and look; `strobe check` (296) at the end; the board stays marked rough. Not: a picture for a whole frame, a figure from one path, words as outlines.

## Tests

- Each command, its errors and undo. `draw` in a frame that was moved. A new board's layers, and an old one with one layer.
- `figure` with every pose and build as one picture: look at it and correct proportions until each pose can be named without its label.
- Turning `leftArm` moves lower arm and hand along.
- `made`: change one of three things by hand, `redraw` takes two. Move the frame: still two. Undo by hand: three.
- New pose from this: one shot changes, the picture of the other is equal.
- `recolor`: a scene, a clip and a board; the count; a Final drawing stays; `redraw` still knows the agent's shapes afterwards.
- A board of six shots and a title screen made only with commands, written by you as a script in the tests' folder: render, look, and count: under 120 shapes a frame.
- Window: the list of layers; choose Characters and draw; hide it; picture. New pose, picture.

## Left out

Measuring (296), final characters from a sheet (880), perspective helpers, drawing by a picture model.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core draw` and `scripts/hidden.sh nsh test --target linux Draw.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
