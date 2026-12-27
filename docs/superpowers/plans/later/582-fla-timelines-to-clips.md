# Timelines of a .fla become clips with parts, labels and names
<!-- dangle: depends=580 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `.agents/skills/scene-format/SKILL.md` and `crates/strobe-cli/src/flash/`.

## Goal

`strobe import-fla` makes real clips: characters made of named parts, with their layers, keys, tweens, frame labels, buttons and text. They open in the editor and can be changed part by part. The main timeline becomes scenes.

Files: new `crates/strobe-cli/src/flash/xfl/timeline.rs`, `motion.rs`, `text.rs`, `flash/choices.rs` (from 578); `mod.rs`; `flash/clips.rs` (shared helpers of 190 made reachable); `crates/strobe-cli/tests/xfl.rs`; `README.md`.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## Size, place and pivot

A symbol's own zero point can lie anywhere; a clip's box begins at its top left. As in 190: the clip's `size` is the bounds of all its frames, everything in it moves by the same amount, and the instance's box is worked out from its `Matrix` with the function 190 has. Then the `pivot`:

- normally the symbol's zero point, so that `x` and `y` in game code are what `x` and `y` were in the old scripts;
- when the instance is turned or resized by a tween: its `transformationPoint` (a `Point` in the symbol's own coordinates), or the arm turns around the wrong end.

**A symbol in the library stays one clip,** even with one frame and used once: 190's rule that turns such sprites into groups is not for `.fla` files. Every movement that uses the arm names the same `Arm.clip.json`. Never copy a part's drawing into the clip that uses it. That is what makes a remaster possible: change the arm once, and it is new everywhere (583 proves it).

**Mirrored stays mirrored.** Tiles and parts are often one drawing, turned around. A `Matrix` whose `a*d - b*c` is below 0 is `flip: true`, through `set_placing` (030), which also finds the turn and slant that go with it; both sides negative is half a turn, not a flip. The box stays positive. In motion objects a `Scale_X` or `Scale_Y` below 0 is the same. When the sign changes from one key to the next there is nothing in between: the first key holds and has no tween, with a note. When it changes inside a motion object, put a key at that frame. `track` (581) never joins a mirrored with an unmirrored frame. This also holds for bitmaps, groups and masks.

## Timelines

| In the file | In Strobe |
|---|---|
| `DOMTimeline` in the document | a scene each, `scenes/<name>.scene.json` |
| `DOMLayer`, top first in the file | layers, back to front here, with their names. `visible="false"` is `hidden`, `locked` stays |
| `layerType="folder"`, `parentLayerIndex` | folders (180) |
| `layerType="mask"` and the layers that point to it | a folder with a `mask` layer |
| `layerType="guide"` | left out of the picture: a hidden layer, with a note when something is on it |
| `DOMFrame index duration` | a key at `index + 1` |
| `name` with `labelType="name"` | `labels`. `comment` and `anchor`: only a note |
| an empty `DOMFrame` | an empty key |

Often one layer is called "labels" or "actions" and has nothing to draw. Then it is left out, and what it says is kept.

**Instances:** `DOMSymbolInstance libraryItemName name`. Movie clip: plays by itself. `symbolType="graphic"`: `play: "follow"`, `first: firstFrame + 1`; `loop="play once"` is `once`, `"single frame"` is `hold`. `symbolType="button"`: 505's rules. The **same instance** over following keys keeps its id, by layer, symbol and name, so tweens stay tweens.

`Color`: `alphaMultiplier` is `opacity`; `tintColor` with `tintMultiplier` is `tint`/`tinted`; `brightness` and the rest are `tone`. `blendMode` is `blend`; one we do not have: normal, with a note. **Filters** (glow, shadow, blur, bevel) do not exist in Strobe: a note for each clip that has one, with its numbers, since it says how the thing was meant to look.

## Clips whose frames are choices

`choices.rs` of 578 does this, with its rules, its list and its way of passing a setting on. Two things are better known here: a graphic instance on `single frame` stands still, and several with different `firstFrame` are proof that something chooses; one that loops speaks against it. An instance that always shows one frame gets `"set": { "look": "rifle" }`; a key that shows another one gets another `set`, with the same id. That is how an animation changes a face. The scripts searched are those in this `.fla` and of `--as`.

## Tweens

- `tweenType="motion"` (the older kind): a tween from this key to the next, `acceleration` -100 to 100 as the ease, `motionTweenRotate` and `motionTweenRotateTimes` as full turns. 581's `track` must not break it up into more keys.
- `tweenType="shape"`: the two keys' drawings with `to`, as SWF morphs are today. `MorphShape` holds both outlines already matched, point by point (`startPointA`, `controlPointA`, `anchorPointA` and B; numbers in pixels here, as `1.5, #0.C5`). Use these if today's morph code needs matched outlines; else the drawings of the two frames.
- `tweenType="motion object"` (CS4 and later; **in a real file these were 5 of 6 tweens, all the characters' walking and shooting**): `motion.rs`. In `motionObjectXML/AnimationCore`, for each `Property id`, a list of `Keyframe timevalue anchor previous next`:
  - `timevalue` counts in thousandths of a frame: 11000 is 11 frames after the first.
  - In `anchor="0,13.77"` the second number is the value. `previous` and `next` are the handles of a cubic Bézier, with time first and in the same units; equal to the anchor: a straight line. Straight lines go through the ease of `TimeMap` (`TimeMapIndex`, `strength` -100 to 100).
  - `Motion_X`, `Motion_Y`: pixels **from the instance's place**. `Rotation_Z`: degrees, `Scale_X`, `Scale_Y`: per cent; these two are **whole values**, not differences: the first equals the instance's own. `Skew_X`, `Skew_Y`: degrees. `Alpha_Amount` per cent.
  - Turning and size happen around the `transformationPoint`.
  - Way: work out every frame, then let 581's `track` find the few keys that say the same, with a tolerance of 0.1 pixels.
  - `orientToPath`, 3D and others: a note.

## Buttons

`symbolType="button"`: frames 1, 2, 3, 4 are up, over, down, hit. A clip with `up`, `over`, `down`, a missing one takes the one before; the fourth goes on a layer `hit` (505). **Words on it become a setting:** when all frames show one static text with the same words, it is a text `{label}` with the setting `label`, and the old words as its value. Then one button can stand for many. When buttons differ only in their words, say so in the notes ("btnPlay, btnBack and 11 more look the same but for the words"), and do not join them.

## Text: text.rs

`DOMStaticText`, `DOMDynamicText`, `DOMInputText` to text shapes (200): `matrix`, `width`, `height`, runs with `face`, `size`, `fillColor`, `alignment`, `lineSpacing`. Several looks in one text: the first counts, with a note. `left` moves the box. `face` such as `Impact*` or `Arial-BoldMT`: a style in `fonts/styles.json` for each face, size and alignment, named after them, in `Inter` until the maker puts the font there. `fit: "shrink"` keeps the words in their box.

Dynamic text with a `name` keeps it and gets a setting of the same name in its clip or scene, shown as `{name}`, with the old words as its value. Code then writes `this.score = 12`. A name that is taken by `Clip` (500) gets `Text` behind it, with a note. Input text: the same, with the note "Typing is not possible here."

## Sounds and frames

`DOMFrame soundName soundSync`: `stream` is a sound on the timeline; `event` (left out) and `start` are `sync: "event"`; `stop` ends it (`until`). `soundLoop` is `repeat`. A frame whose script is only `stop();` gets `calls: [{at, "stop": true}]`, only `gotoAndPlay("x")` or `gotoAndStop`: `play` or `goto`. Any other script goes to `references/flash/scripts/`, one file for each clip, with `// frame 13 "land"` before each, through `scripts.rs` (585); the pieces of a script split at `]]>` are joined.

## In the end

The output, the notes, `library.csv` and `--again` are 584's. Use its code for all that is the same (labels, names that are taken, text styles, buttons); do not write it twice.

**Both files:** `strobe import-fla game.fla <folder> --swf game.swf` takes from the `.swf` only what the `.fla` lacks: symbols by class name that are not there. A `.swf` that was published later than the `.fla` was saved can have more.

## Tests

- A character of three named parts on layers, walking for 15 frames with a motion object: `strobe look` gives the names; the arm's joint stays within 0.5 pixels where the numbers put it.
- Bézier handles, a straight line with ease, a rotation that begins at 60 degrees, a size that begins at 50 per cent.
- Graphic, button and movie clip instances on one frame show the right frames.
- A part with one frame that is used once is a clip.
- Mirrored: a part, a bitmap and a part inside a mirrored part, each with a turn: corners within 0.1 of the matrix; a motion object whose `Scale_X` goes from 100 to -100; a mirrored key after an unmirrored one makes no tween.
- Choices: a graphic on single frames; a face that changes in a key. The rest is tested in 578.
- A frame script with `]]>` split over two pieces. With `--swf`: a symbol missing in the `.fla` comes along, one that is there is not replaced.
- 583's character once more, written as a `.fla`: points 1 to 7 of that plan hold.
- A mask, a folder, a guide; a shape tween halfway; an old motion tween stays one tween.
- A button: words as a setting; its `hit`.
- Dynamic text: `strobe play` sets it and the picture changes.
- `strobe check` says nothing.
- The same small animation as `.fla` and as `.swf`: pictures of 5 frames differ by less than 1 in 255 on average.
- By hand, with a real file: pictures of ten clips beside what the old game shows. Say what is wrong; mend what is a mistake of ours and frequent.

## Left out

Understanding scripts, filters, 3D, inverse kinematics (`IKTree`), video, components, exactness of the last pixel.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test xfl`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
