---
name: clips
description: Use when making, changing or showing a Strobe clip (library/*.clip.yaml) - instances, settings, other sizes, buttons, menus, and actions on a press or a frame, also in scenes.
---

# Clips

The file of a clip is written like that of a scene. How to write it, its shapes and its tweens are in `.agents/skills/scenes/SKILL.md`: read that first if you will draw in the clip.

A clip is a drawing with its own size, layers and timeline, in `library/`. Scenes show **instances** of it, and a change to the clip changes them all. Make one for anything used twice, or that moves inside itself: a ball that squashes, a walk, blinking eyes. This is `library/Ball.clip.yaml`:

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
- In a tween an instance moves, turns and changes color. With another `src` on the next key, it changes on that key. It never turns into another shape: it fades.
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
| `text` | Text. A shape of the kind `text` shows it with `text: "{label}"`, see Text in the scenes skill. |
| `number` | A number, within `min` and `max` when they are given. |
| `yesno` | `true` or `false`. |
| `color` | A color, in quotes: `"#ff8800"`. |
| `choice` | One of `options`. |
| `picture`, `clip`, `sound` | A file: `.png`, `.clip.yaml` or a sound. `null` for nothing. Sounds are not played yet. |

A name starts with a letter and holds only letters, digits and `_`. Names that every clip has already are an error, such as `x`, `w`, `name`, `play` and `visible`. `strobe check` tells about the others, such as `depth`, `add` and `onPress`, and about instances with such a `name`.

`tie` makes a part of a shape follow a setting **of the file the shape is in**. It holds in every frame and wins over a tween, but each key lists it again, like all of a shape. Keep the fixed value beside it.

| Tie | Setting | What it does |
|---|---|---|
| `fill`, `stroke` | `color` | Takes the color. How far it is seen through stays its own. |
| `opacity` | `number` | 0 to 1, multiplied with its own. |
| `show` | `yesno`, or `name=option` of a `choice` | Drawn only when yes, or when that option is chosen. |
| `src` | `picture` on `pixels`, `clip` on `clip` | Shows another file. `null` draws nothing. |
| `set.<name>` | The same type | On an instance: passes the setting on to it. |

**Other sizes:** an instance stretches the whole clip, corners and outlines too. With `resize: pins` on the clip it is laid out again: each shape directly on a layer keeps its distance to the edges in its `pin`: `left`, `right`, `top`, `bottom`. Both sides: it grows with the clip. One side: it keeps its size and moves with that edge. Neither: it keeps its size, and its middle stays at the same part of the clip.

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

- **To see a state,** draw it: a scene for trying, with an instance that has `play: hold, first: 2`, rendered as a picture. Delete that scene afterwards. Pictures and videos of the real scene show only `up`.
- **A layer named `hit`** sets where it can be pressed, and is never drawn. The outlines on it count, also without a fill. One drawing on frame 1 is enough for all states. Without this layer only what is painted can be pressed: give thin lettering and small buttons one.

What one button does is on its instance:

```yaml
- {id: shape-9, kind: clip, name: startButton, x: 540, y: 600, w: 200, h: 60, src: library/Start.clip.yaml, press: {goto: level-1}, says: Start the game}
```

| Field of an instance | Meaning |
|---|---|
| `press` | One action, done when it is pressed: down and up on it. Works on any clip, also one without `up`. |
| `says` | What a screen reader says for it. |
| `off` | `true`: it is switched off and does not react. In the running game it shows the label `off`, or else `up` at half strength; pictures and videos always show `up`. |

An action is one of these. On `press` it works on the scene or clip that holds the button, on a frame on the timeline it is in:

| Action | What it does |
|---|---|
| `{stop: true}` | Stops the timeline. |
| `{play: open}` | Plays from that label to the next one, round and round. |
| `{goto: level-1}` | Opens that scene: its file's name without folder and ending. When the timeline has a label of that name, it goes there and stands still. |
| `{sound: click}` | Plays a sound from `audio/`, or else from `music/`: the file's path in there without its ending, such as `steps/gravel-1`. |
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

Then follow `.agents/skills/check-your-work/SKILL.md`.
