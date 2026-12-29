---
name: scenes
description: Use when making or changing a Strobe scene (scenes/*.scene.yaml), or the drawings in a clip - layers, keys, shapes, tweens, timing, captions and sound.
---

# Scenes

## Look first, and change little

Before you read a scene file, let Strobe tell what is in it. That is short, however long the file is:

```sh
strobe look scenes/a.scene.yaml                # its layers, front first, with their ids and keys
strobe look scenes/a.scene.yaml --frame 13     # every shape on frame 13, with its id, place, size and colors
```

For one thing in a scene that is there already, a command is safer than writing the file: the rest stays as it is, and it says what is different.

```sh
strobe change scenes/a.scene.yaml '{"do":"set_layer","layer":"layer-2"}' '{"do":"set_frame","frame":13}' '{"do":"select","ids":["ball"]}' '{"do":"place","h":84}'
```

- Each call begins on frame 1 of the layer in front, with nothing selected. So go to the layer and the frame first.
- A change between two keys makes a key there. When one command fails, nothing is saved. `--try` only says what would be different.
- `strobe commands` lists the editing commands, and `strobe commands shape` shows those about shapes, with examples.
- Then look at it: `strobe picture scenes/a.scene.yaml --frames 11-16`.

For a new scene, or much at once, write the file.

## The file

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
- **Colors always in quotes:** `fill: "#ef4444"`. Without them `#` begins a comment.
- Other words need quotes when they hold `: ` or ` #`, look like a number, `true` or `false`, or, within `{ }`, hold a comma or a bracket: `{at: 1, text: "Run, Ada!"}`, `name: "7"`.
- An empty key is `shapes: []`.
- Comments begin with `#`. They stay when the person saves in Strobe.
- Older projects have scenes as `.scene.json` and clips as `.clip.json`. They work, with the same fields. `strobe to-yaml` changes a whole project over; do not have the same scene in both forms.

## The scene

- `strobe` is the format's version: always 1. `strobe`, `name`, `size`, `fps`, `length` and `layers` are needed. Without `background` a scene is white.
- **Frames count from 1.** Frame 13 at 24 fps is half a second in: seconds = (frame - 1) / fps.
- `length` is the number of frames: two seconds at 24 fps are 48. A drawing after the last frame is never seen, so raise `length` with it.
- `background` is one color for the whole scene. For a sky that changes, tween a `rect` as large as the scene on the layer at the back.
- x goes right and y goes down, from the top left corner. x and y are a shape's top left corner, before it is turned.
- Colors are `#rgb`, `#rrggbb` or `#rrggbbaa`. Names such as "red" are an error, and so is any field not described here.

## Layers and keys

- The first layer is at the back, and so is the first shape in a key.
- A layer has an `id` of its own, a `name` and `keys`. It can be `hidden: true` or `locked: true`. A hidden layer is not in the video either.
- A key is a drawing at frame `at`. It lists **everything** the layer shows, not only what changed, and stays until the next key. `shapes: []` shows nothing.
- Give a thing that moves often a clip or a layer of its own, so that a key has little to repeat.

## Tweens

- `tween` on a key makes the frames between it and the **next** key: `linear`, `in` (starts slow, for falling), `out` (ends slow, for rising), `smooth` (both). Without it, the drawing holds and then jumps.
- **The same `id` in two keys is the same thing at two moments.** Place, size, turn, colors, outline and opacity change together. Keep ids the same, and never use one for something else.
- The `points` of a path move too, each to the one at the same place in the list, when both keys have as many points and the same `closed` and `smooth`. Otherwise the whole outline turns into the other one.
- Shapes of a different kind turn into each other, such as a circle into a star. A shape with no partner fades in or out.
- Drawings from files move, turn and change size, but one file does not turn into another: that changes on the next key. A picture (`pixels`) keeps moving until then.

## Shapes

All have `id`, `kind`, `x`, `y`, `w`, `h`. Left out when not needed: `rot` (degrees clockwise around the middle, or around `pivot`), `fill`, `stroke` (outline color), `width` (outline, 4 when left out), `opacity` (0 to 1).

- `blend` on any shape is how its colors meet what is behind it: `normal` (when left out), `multiply`, `screen`, `overlay`, `hard` (hard light), `darken`, `lighten`, `add`, `subtract`, `difference`. It does not tween: it changes on the next key.
- `rect` and `ellipse`: need nothing more. Without `fill` or `stroke` they cannot be seen.
- `path`: `points` such as `[[0, 0], [50, 80], [100, 0]]`, counted from the shape's x and y. `closed: true` joins the end to the start, `smooth: true` makes a curve through the points.
- **The `points` of a path decide its size, not `w` and `h`.** Those have to be there: `w` is the largest x among the points less the smallest, `h` the same for y, so `w: 100, h: 80` for the ones above. Wrong ones are put right when the file is read; they never stretch the points. For a larger path, write larger points.
- `art`: a drawing from an SVG file, stretched to the box: `src: library/hero/hero-idle.svg`. Keep w and h in the proportions of its viewBox. `flip: true` mirrors it, `skew` slants it in degrees, `tint: "#ff0000", tinted: 0.5` colors it halfway.
- `pixels`: a picture from a PNG file in the project, stretched to the box: `src: library/hero/blush.png`. It turns, mirrors and is colored like `art`, and has no `fill`, `stroke`, `points` or `inside`. `crisp: true` keeps hard pixel edges when it is enlarged, for pixel art. A picture has a set resolution, so make it at least as large as it will be shown. Put it `inside` another shape to cut it off with a clean edge.
- `clip`: shows a clip from `library/`, a drawing with a timeline of its own: `src: library/Ball.clip.yaml`. Use one for anything that is there twice, moves inside itself or can be pressed. How: `.agents/skills/clips/SKILL.md`.
- `map`: a window onto a map made of tiles: `src: levels/hill.map.yaml, look: [4, 2], zoom: 1.5`. How: `.agents/skills/maps/SKILL.md`.

- `text`: words, in one of the project's text styles. See "Text" below.

There are no cameras yet. Do not invent fields for them.

## Text

```yaml
- {id: shape-4, kind: text, x: 440, y: 80, w: 400, h: 60, text: "Press Play\nto begin", style: Title, fill: "#ef4444"}
- {id: small, kind: text, x: 440, y: 150, w: 400, h: 30, text: v1, style: Text, letters: {size: 14, align: right}, fit: shrink, fill: "#1f2430"}
```

| Field | Meaning |
|---|---|
| `text` | The words. Always there, may be `""`. `\n` in double quotes is a new line. |
| `style` | A name from `fonts/styles.yaml`. Left out: `Text`. |
| `letters` | Any of `font`, `size`, `line`, `spacing`, `weight`, `align`, `valign`, `also`, for this shape only. |
| `fit` | Left out: words wrap at `w`. `line`: never wraps, and `w` only says from where it goes on. `shrink`: never wraps, and is made smaller until it fits `w` and `h`. |

- Without `fill` or `stroke` the words cannot be seen. `stroke` is an outline around the letters.
- `rot`, `skew`, `opacity`, `blend`, `tie` and `pin` work as on every shape. With `inside`, what it holds shows only within the letters.
- The box cuts nothing off: words that need more room stick out below. Look at a picture.
- In a tween, place, size, turn, colors and the `size` and `spacing` of the letters change together. The words change on the next key. Text turns into no other kind of shape: it fades.

**Text that shows a value** has the name of a setting in braces. The settings are those of the file the text is in, for a clip as each instance fills them in:

```yaml
strobe: 1
name: Score
size: [1280, 720]
fps: 24
length: 24
settings:
  - {name: score, type: number, value: 12500}
  - {name: left, type: number, value: 65}
layers:
  - id: layer-1
    name: Score
    keys:
      - at: 1
        shapes:
          - {id: score, kind: text, x: 20, y: 20, w: 300, h: 30, text: "Score {score:,}  {left:m:ss}", fill: "#1f2430"}
```

| Written | Value | Shows |
|---|---|---|
| `{score}` | 12500 | 12500 |
| `{score:,}` | 12500 | 12,500 |
| `{score:0000}` | 42 | 0042 |
| `{price:0.00}` | 4.5 | 4.50 |
| `{price:,0.00}` | 1234.5 | 1,234.50 |
| `{left:m:ss}` | 65.4 seconds | 1:05 |
| `{left:h:mm:ss}` | 3725 | 1:02:05 |
| `{{` and `}}` | | { and } |

- There are no other ways to write a number. A `yesno` shows `yes` or `no`. A `picture`, `clip` or `sound` cannot be shown in a text.
- The scene's own `settings` hold sample values for live data: the editor and a video show them, a game begins with them, and its code changes them: `this.score = 10`. Shapes of the scene can be tied to them too, as in a clip.
- A clip does not see the scene's settings. Pass one on: `tie: {set.score: score}` on the instance.
- **Make one Button clip with a `label`, not a clip for each word:** `text: "{label}"` in the clip, and `set: {label: Play}` on the instance.
- A name that is no setting is shown as it is written, braces and all, and `strobe check` tells.

The styles are in `fonts/styles.yaml`, one file for the whole project:

```yaml
strobe: 1
styles:
  - {name: Text, font: fonts/Inter.ttf, size: 24}
  - name: Title
    font: fonts/Inter.ttf
    size: 46
    weight: 800
    align: center
    sets: [basic]
    chars: ♥★
```

| Field | Left out |
|---|---|
| `font`: a `.ttf` or `.otf` file in the project | that of the style `Text` |
| `size`: in units of the scene | 24 |
| `line`: the height of a line, as a part of the size | 1.2 |
| `spacing`: units between letters | 0 |
| `weight`: 1 to 1000, for fonts that have a range | the font's own |
| `align`: `left`, `center`, `right`; `valign`: `top`, `middle`, `bottom` | `left`, `top` |
| `also`: a list of more fonts, tried in order for characters the first one lacks | none |
| `sets`: `numbers`, `basic`, `latin`, `greek`, `cyrillic`; `chars`: more characters. What a finished game keeps for words that change | none |

- **Change the style, not each shape.** A new look that is used twice is a new style.
- Only fonts in the project are used, never those of the computer. Put a font in `fonts/` with its licence.
- `strobe check` tells of a style or font that is not there, and of characters that no font has. Those show as an empty box.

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

## Captions and sound

- A caption shows from its frame until the next one. Empty text ends it.
- A sound starts at frame `at` and plays to its end. `skip: 1.5` leaves out its first 1.5 seconds. WAV, MP3, OGG and FLAC play. There is no volume setting: change the file.
- Put a sound on the frame where the thing is seen to happen.

## Timing that looks right

- Contact is short: 2 or 3 frames of squash. Keep the area about the same: wider means flatter.
- Hold an important pose for at least 8 frames. Words need about a second for every three.
- Ease: things that fall speed up (`in`), things thrown up slow down (`out`). `linear` suits machines and scrolling.

Then follow `.agents/skills/check-your-work/SKILL.md`. Strobe writes the file in the form shown here when the person saves, so line breaks may change.
