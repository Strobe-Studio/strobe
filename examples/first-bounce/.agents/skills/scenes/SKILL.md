---
name: scenes
description: Use when making or changing a Strobe scene (scenes/*.scene.yaml) or clip (library/*.clip.yaml) - layers, drawings on frames, tweens, timing, settings, buttons, actions, captions and sound.
---

# Scenes

A scene is one YAML file in `scenes/`. This one is complete: a ball falls, squashes and springs back.

```yaml
strobe: 1
name: Ball drop
size: [1280, 720]
fps: 24
length: 36
background: "#fde7c3"
audio:
  - {src: audio/bounce.wav, at: 13}
captions:
  - {at: 1, text: Look out!}
  - {at: 13, text: ""}
layers:
  - id: layer-1
    name: Ground
    keys:
      - at: 1
        shapes:
          - {id: ground, kind: rect, x: 0, y: 560, w: 1280, h: 160, fill: "#92400e"}
  - id: layer-2
    name: Ball
    keys:
      - at: 1
        tween: in
        shapes:
          - {id: ball, kind: ellipse, x: 580, y: 100, w: 120, h: 120, fill: "#ef4444", stroke: "#1f2430"}
      - at: 13 # it hits the ground
        tween: out
        shapes:
          - {id: ball, kind: ellipse, x: 560, y: 476, w: 160, h: 84, fill: "#ef4444", stroke: "#1f2430"}
      - at: 16
        tween: out
        shapes:
          - {id: ball, kind: ellipse, x: 586, y: 424, w: 108, h: 136, fill: "#ef4444", stroke: "#1f2430"}
      - at: 30
        shapes:
          - {id: ball, kind: ellipse, x: 580, y: 200, w: 120, h: 120, fill: "#ef4444", stroke: "#1f2430"}
```

## Writing the file

- Two spaces for each level, no tabs. One line in `{ }` for each shape; one that holds others is written over several lines.
- **Colours always in quotes:** `fill: "#ef4444"`. Without them `#` begins a comment.
- Other words need quotes when they hold `: ` or ` #`, look like a number, `true` or `false`, or, within `{ }`, hold a comma or a bracket: `{at: 1, text: "Run, Ada!"}`, `name: "7"`.
- An empty key is `shapes: []`.
- Comments begin with `#`. They stay when the person saves in Strobe.
- Older projects have scenes as `.scene.json` and clips as `.clip.json`. They work, with the same fields. `strobe to-yaml` changes a whole project over; do not have the same scene in both forms.

## The scene

- `strobe` is the format's version: always 1. `strobe`, `name`, `size`, `fps`, `length` and `layers` are needed. Without `background` a scene is white.
- **Frames count from 1.** Frame 13 at 24 fps is half a second in: seconds = (frame - 1) / fps.
- `length` is the number of frames. A drawing after the last frame is never seen, so raise `length` with it.
- x goes right and y goes down, from the top left corner. x and y are a shape's top left corner, before it is turned.
- Colours are `#rgb`, `#rrggbb` or `#rrggbbaa`. Names such as "red" are an error, and so is any field not described here.

## Layers and keys

- The first layer is at the back, and so is the first shape in a key.
- A layer has an `id` of its own, a `name` and `keys`. It can be `hidden: true` or `locked: true`. A hidden layer is not in the video either.
- A key is a drawing at frame `at`. It lists **everything** the layer shows, not only what changed, and stays until the next key. `shapes: []` shows nothing.
- Give a thing that moves often a clip or a layer of its own, so that a key has little to repeat.

## Tweens

- `tween` on a key makes the frames between it and the **next** key: `linear`, `in` (starts slow, for falling), `out` (ends slow, for rising), `smooth` (both). Without it, the drawing holds and then jumps.
- **The same `id` in two keys is the same thing at two moments.** Place, size, turn, colours, outline and opacity change together. Keep ids the same, and never use one for something else.
- The `points` of a path move too, each to the one at the same place in the list, when both keys have as many points and the same `closed` and `smooth`. Otherwise the whole outline turns into the other one.
- Shapes of a different kind turn into each other, such as a circle into a star. A shape with no partner fades in or out.
- Drawings from files move, turn and change size, but one file does not turn into another: that changes on the next key. A picture (`pixels`) keeps moving until then.

## Shapes

All have `id`, `kind`, `x`, `y`, `w`, `h`. Left out when not needed: `rot` (degrees clockwise around the middle, or around `pivot`), `fill`, `stroke` (outline colour), `width` (outline, 4 when left out), `opacity` (0 to 1).

- `blend` on any shape is how its colours meet what is behind it: `normal` (when left out), `multiply`, `screen`, `overlay`, `hard` (hard light), `darken`, `lighten`, `add`, `subtract`, `difference`. It does not tween: it changes on the next key.
- `rect` and `ellipse`: need nothing more. Without `fill` or `stroke` they cannot be seen.
- `path`: `points` such as `[[0, 0], [50, 80], [100, 0]]`, counted from the shape's x and y. `closed: true` joins the end to the start, `smooth: true` makes a curve through the points.
- **The `points` of a path decide its size, not `w` and `h`.** Those have to be there: `w` is the largest x among the points less the smallest, `h` the same for y, so `w: 100, h: 80` for the ones above. Wrong ones are put right when the file is read; they never stretch the points. For a larger path, write larger points.
- `art`: a drawing from an SVG file, stretched to the box: `src: library/hero/hero-idle.svg`. Keep w and h in the proportions of its viewBox. `flip: true` mirrors it, `skew` slants it in degrees, `tint: "#ff0000", tinted: 0.5` colours it halfway.
- `pixels`: a picture from a PNG file in the project, stretched to the box: `src: library/hero/blush.png`. It turns, mirrors and is coloured like `art`, and has no `fill`, `stroke`, `points` or `inside`. `crisp: true` keeps hard pixel edges when it is enlarged, for pixel art. A picture has a set resolution, so make it at least as large as it will be shown. Put it `inside` another shape to cut it off with a clean edge.

## Shapes inside a shape

A shape can hold others in `inside`, back to front. They move, turn, stretch and tween with it. This arm swings from the shoulder:

```yaml
strobe: 1
name: Arm
size: [1280, 720]
fps: 24
length: 24
background: "#ffffff"
layers:
  - id: layer-1
    name: Arm
    keys:
      - at: 1
        tween: smooth
        shapes:
          - id: arm
            kind: group
            name: left arm
            x: 400
            y: 200
            w: 120
            h: 60
            rot: -30
            pivot: [0, 0.5]
            inside:
              - {id: sleeve, kind: rect, x: 0, y: 10, w: 80, h: 40, fill: "#3b82f6"}
              - {id: hand, kind: ellipse, x: 70, y: 5, w: 50, h: 50, fill: "#fca5a5"}
      - at: 24
        shapes:
          - id: arm
            kind: group
            name: left arm
            x: 400
            y: 200
            w: 120
            h: 60
            rot: 45
            pivot: [0, 0.5]
            inside:
              - {id: sleeve, kind: rect, x: 0, y: 10, w: 80, h: 40, fill: "#3b82f6"}
              - {id: hand, kind: ellipse, x: 70, y: 5, w: 50, h: 50, fill: "#fca5a5"}
```

- `group` only holds shapes, at least one. It has no `fill`, `stroke` or `points` of its own and cuts nothing off.
- `rect`, `ellipse`, `art` and a closed `path` can hold shapes too. Those show over its fill, under its outline and **only within its outline**: good for shading on a ball. An open path cannot hold any.
- x and y inside count from the top left corner of the holder's box, before it is turned. They stay the same when the holder moves.
- `view`: `[w, h]`, the size that what is inside was drawn for. To squash or stretch a holder with its contents, change its `w` and `h` and set `view` to the size it had. Left out: its own `w` and `h`, so nothing stretches.
- `pivot`: the point it turns around, as a part of its box. `[0, 0]` is the top left, `[1, 1]` the bottom right, `[0, 0.5]` the middle of the left side. Left out: the middle. Works on every shape.
- `name`: what people call it. Free text, the same in every key.
- **An `id` is used once in a key, at every depth.** For a tween, keep a shape in the same holder in both keys: one that moves into or out of a group fades instead. A group does not turn into another kind of shape.
- `opacity`, `blend` and `tint` on a holder count for all that is inside. `flip` and `skew` work on every kind.
- At most 32 levels deep.

## Clips

A clip is a drawing with its own size, layers and timeline, in `library/`. Scenes show **instances** of it, and a change to the clip changes them all. Make one for anything used twice, or that moves inside itself: a ball that squashes, a walk, blinking eyes. The file is like a scene's. This is `library/Ball.clip.yaml`:

```yaml
strobe: 1
name: Ball
size: [120, 120]
fps: 12
length: 6
labels:
  - {at: 1, name: idle}
  - {at: 4, name: squash}
layers:
  - id: layer-1
    name: Body
    keys:
      - at: 1
        shapes:
          - {id: body, kind: ellipse, x: 0, y: 0, w: 120, h: 120, fill: "#ef4444"}
      - at: 4
        shapes:
          - {id: body, kind: ellipse, x: -10, y: 30, w: 140, h: 90, fill: "#ef4444"}
```

- Leave `background` out, so the clip is see-through. Shapes may stick out of `size`; they are not cut off.
- `labels` name frames, each name once. They work in scenes too.
- A clip with a label `up` is a button: see Buttons and actions.

A scene, or another clip, shows it with shapes of the kind `clip`:

```yaml
strobe: 1
name: Three balls
size: [1280, 720]
fps: 24
length: 48
background: "#ffffff"
layers:
  - id: layer-1
    name: Balls
    keys:
      - at: 1
        shapes:
          - {id: ball, kind: clip, name: ball, x: 200, y: 140, w: 120, h: 120, src: library/Ball.clip.yaml}
          - {id: flat, kind: clip, x: 500, y: 140, w: 120, h: 120, src: library/Ball.clip.yaml, play: hold, first: 4}
          - {id: last, kind: clip, x: 800, y: 140, w: 240, h: 240, src: library/Ball.clip.yaml, play: follow, first: 2, once: true}
```

| Field | Meaning |
|---|---|
| `src` | The clip's file. |
| `play` | Left out: it plays by itself from the moment it appears, through later keys with the same `id` and `src`. `follow`: it counts from the key it sits on, so it starts again on each key. `hold`: it shows one frame, good for mouth shapes. |
| `first` | The clip's frame to start from, or to hold. Left out: 1. |
| `once` | `true`: it stops on its last frame. Left out: it repeats. |

- The box shows the clip's whole `size`, stretched. Keep w and h in its proportions, unless the clip has pins (see Settings).
- **Drawing a clip anew,** such as an arm that several movements use: keep the clip's `size`, and keep the joint (the shoulder) at the same x and y in it. The drawing itself may be larger or smaller and stick out of `size`. The `pivot` is kept by each instance, not by the clip, so with another `size` every instance stretches the drawing, and a joint that is not at the same part of the box moves away.
- `rot`, `skew`, `flip`, `pivot`, `opacity`, `blend` and `tint` work on the whole instance. It has no `fill`, `stroke`, `points` or `inside`.
- In a tween an instance moves, turns and changes colour. With another `src` on the next key, it changes on that key. It never turns into another shape: it fades.
- The clip keeps its own `fps`: 12 in a scene of 24 shows each frame twice.
- A clip cannot be inside itself, also not through others. `strobe check` says so.
- Sound in a clip is not heard. Put it in the scene.

## Settings

A clip can list `settings` that each instance fills in for itself. **Make one clip with settings, not ten copies of it:** a change to the clip then reaches them all. This is `library/Button.clip.yaml`:

```yaml
strobe: 1
name: Button
size: [200, 60]
fps: 24
length: 3
resize: pins
labels:
  - {at: 1, name: up}
  - {at: 2, name: over}
  - {at: 3, name: down}
settings:
  - {name: label, type: text, value: Button}
  - {name: color, type: color, value: "#ffcf3f"}
  - {name: strength, type: number, value: 1, min: 0, max: 1}
  - {name: badge, type: yesno, value: false}
  - {name: mood, type: choice, value: calm, options: [calm, angry]}
  - {name: icon, type: clip, value: null}
layers:
  - id: layer-1
    name: Button
    keys:
      - at: 1
        shapes:
          - {id: back, kind: rect, x: 0, y: 0, w: 200, h: 60, fill: "#ffcf3f", tie: {fill: color, opacity: strength}, pin: [left, right, top, bottom]}
          - {id: icon, kind: clip, x: 10, y: 10, w: 40, h: 40, src: library/Star.clip.yaml, tie: {src: icon}, pin: [left]}
          - {id: dot, kind: ellipse, x: 184, y: -6, w: 22, h: 22, fill: "#ef4444", tie: {show: badge}, pin: [right, top]}
          - {id: brows, kind: path, x: 90, y: 20, w: 20, h: 6, stroke: "#1f2430", points: [[0, 0], [10, 6], [20, 0]], tie: {show: mood=angry}}
```

An instance keeps in `set` only what differs from the clip's own values. The second one here sits in another clip, with settings `okLabel` and `color` of its own, and passes those on:

```yaml
- {id: shape-9, kind: clip, name: playButton, x: 540, y: 600, w: 260, h: 60, src: library/Button.clip.yaml, set: {color: "#22c55e", icon: library/Play.clip.yaml}}
- {id: ok, kind: clip, x: 20, y: 200, w: 200, h: 60, src: library/Button.clip.yaml, tie: {set.color: color, set.label: okLabel}}
```

| `type` | `value` |
|---|---|
| `text` | Text. Nothing shows it yet. |
| `number` | A number, within `min` and `max` when they are given. |
| `yesno` | `true` or `false`. |
| `color` | A colour, in quotes: `"#ff8800"`. |
| `choice` | One of `options`. |
| `picture`, `clip`, `sound` | A file: `.png`, `.clip.yaml` or a sound. `null` for nothing. Sounds are not played yet. |

A name starts with a letter and holds only letters, digits and `_`. Names that every clip has already are an error, such as `x`, `w`, `name`, `play` and `visible`. `strobe check` tells about the others, such as `depth`, `add` and `onPress`, and about instances with such a `name`.

`tie` makes a part of a shape follow a setting **of the file the shape is in**. It holds in every frame and wins over a tween, but each key lists it again, like all of a shape. Keep the fixed value beside it.

| Tie | Setting | What it does |
|---|---|---|
| `fill`, `stroke` | `color` | Takes the colour. How far it is seen through stays its own. |
| `opacity` | `number` | 0 to 1, multiplied with its own. |
| `show` | `yesno`, or `name=option` of a `choice` | Drawn only when yes, or when that option is chosen. |
| `src` | `picture` on `pixels`, `clip` on `clip` | Shows another file. `null` draws nothing. |
| `set.<name>` | The same type | On an instance: passes the setting on to it. |

**Other sizes:** an instance stretches the whole clip, corners and all. With `resize: pins` on the clip it is laid out again: each shape directly on a layer keeps its distance to the edges in its `pin`: `left`, `right`, `top`, `bottom`. Both sides: it grows with the clip. One side: it keeps its size and moves with that edge. Neither: it keeps its size, and its middle stays at the same part of the clip.

## Buttons and actions

These work in the running game. In a video a button only shows `up`, and actions do nothing.

A clip with a label `up` is a button. The game moves it between `up`, `over` (the mouse is on it), `down` (it is held) and `off` by itself, and plays the frames from that label to the next one. Leave out the states it does not need: without `off` it shows `up` at half strength. This is `library/Start.clip.yaml`:

```yaml
strobe: 1
name: Start
size: [200, 60]
fps: 24
length: 3
labels:
  - {at: 1, name: up}
  - {at: 2, name: over}
  - {at: 3, name: down}
calls:
  - {at: 3, sound: click}
layers:
  - id: layer-1
    name: Button
    keys:
      - at: 1
        shapes:
          - {id: back, kind: rect, x: 0, y: 0, w: 200, h: 60, fill: "#ffcf3f"}
      - at: 2
        shapes:
          - {id: back, kind: rect, x: 0, y: 0, w: 200, h: 60, fill: "#ffe08a"}
      - at: 3
        shapes:
          - {id: back, kind: rect, x: 0, y: 3, w: 200, h: 57, fill: "#e0a800"}
  - id: layer-2
    name: hit
    keys:
      - at: 1
        shapes:
          - {id: area, kind: rect, x: -10, y: -10, w: 220, h: 80, fill: "#ff00ff"}
```

- **A layer named `hit`** sets where it can be pressed, and is never drawn. The outlines on it count, also without a fill. One drawing on frame 1 is enough for all states. Without this layer only what is painted can be pressed: give thin lettering and small buttons one.

What one button does is on its instance:

```yaml
- {id: shape-9, kind: clip, name: startButton, x: 540, y: 600, w: 200, h: 60, src: library/Start.clip.yaml, press: {goto: level-1}, says: Start the game}
```

| Field of an instance | Meaning |
|---|---|
| `press` | One action, done when it is pressed: down and up on it. Works on any clip, also one without `up`. |
| `says` | What a screen reader says for it. |
| `off` | `true`: it is switched off and does not react. |

An action is one of these. On `press` it works on the scene or clip that holds the button, on a frame on the timeline it is in:

| Action | What it does |
|---|---|
| `{stop: true}` | Stops the timeline. |
| `{play: open}` | Plays from that label to the next one, round and round. |
| `{goto: level-1}` | Opens that scene: its file's name without folder and ending. When the timeline has a label of that name, it goes there and stands still. |
| `{sound: click}` | Plays a sound from `audio/`, or else from `music/`: the file's name without folder and ending. Not heard yet. |
| `{link: https://example.com}` | Opens an address: `https://`, `http://` or `mailto:`. |
| `{call: land}` | Calls a method of the scene's or clip's own code. Only a name, never code: `land`, not `land()`. |

**On frames:** `calls` in a scene or clip file, next to `labels`. Several on one frame run in their order. This door stays shut until something plays `open`, and stays open after that:

```yaml
labels:
  - {at: 1, name: shut}
  - {at: 2, name: open}
calls:
  - {at: 1, stop: true}
  - {at: 12, sound: creak}
  - {at: 12, stop: true}
```

A call runs when the timeline comes to its frame, on frame 1 when the clip appears. Jumping over a frame does not run it. An instance with `play: hold` runs none.

**Menus:** `menu: true` in a scene or clip file, next to `labels`. While such a clip can be seen, only what is in it reacts to the pointer, and nothing behind or beside it:

```yaml
strobe: 1
name: Pause
size: [600, 400]
fps: 24
length: 1
menu: true
```

There are no text shapes or cameras yet. Do not invent fields for them. Lettering is drawn as paths.

## Captions and sound

- A caption shows from its frame until the next one. Empty text ends it.
- A sound starts at frame `at` and plays to its end. `skip: 1.5` leaves out its first 1.5 seconds. WAV, MP3, OGG and FLAC play. There is no volume setting: change the file.
- Put a sound on the frame where the thing is seen to happen.

## Timing that looks right

- Contact is short: 2 or 3 frames of squash. Keep the area about the same: wider means flatter.
- Hold an important pose for at least 8 frames. Words need about a second for every three.
- Ease: things that fall speed up (`in`), things thrown up slow down (`out`). `linear` suits machines and scrolling.

Then follow `.agents/skills/check-your-work/SKILL.md`. Strobe writes the file in the form shown here when the person saves, so line breaks may change.
