---
name: scenes
description: Use when making or changing a Strobe scene (scenes/*.scene.json) - layers, drawings on frames, tweens, timing, captions and sound.
---

# Scenes

A scene is one JSON file in `scenes/`. This one is complete: a ball falls, squashes and springs back.

```json
{
"strobe": 1, "name": "Ball drop", "size": [1280, 720], "fps": 24, "length": 36, "background": "#fde7c3",
"audio": [{"src":"audio/bounce.wav","at":13}],
"captions": [
  {"at":1,"text":"Look out!"},
  {"at":13,"text":""}],
"layers": [
{"id": "layer-1", "name": "Ground", "keys": [
  {"at": 1, "shapes": [
    {"id":"ground","kind":"rect","x":0,"y":560,"w":1280,"h":160,"fill":"#92400e"}]}]},
{"id": "layer-2", "name": "Ball", "keys": [
  {"at": 1, "tween": "in", "shapes": [
    {"id":"ball","kind":"ellipse","x":580,"y":100,"w":120,"h":120,"fill":"#ef4444","stroke":"#1f2430"}]},
  {"at": 13, "tween": "out", "shapes": [
    {"id":"ball","kind":"ellipse","x":560,"y":476,"w":160,"h":84,"fill":"#ef4444","stroke":"#1f2430"}]},
  {"at": 16, "tween": "out", "shapes": [
    {"id":"ball","kind":"ellipse","x":586,"y":424,"w":108,"h":136,"fill":"#ef4444","stroke":"#1f2430"}]},
  {"at": 30, "shapes": [
    {"id":"ball","kind":"ellipse","x":580,"y":200,"w":120,"h":120,"fill":"#ef4444","stroke":"#1f2430"}]}]}
]}
```

## The scene

- `strobe` is the format's version: always 1. All fields in the first line are needed.
- **Frames count from 1.** Frame 13 at 24 fps is half a second in: seconds = (frame - 1) / fps.
- `length` is the number of frames. A drawing after the last frame is never seen, so raise `length` with it.
- x goes right and y goes down, from the top left corner. x and y are a shape's top left corner, before it is turned.
- Colours are `#rgb`, `#rrggbb` or `#rrggbbaa`. Names such as "red" are an error, and so is any field not described here. JSON has no comments.

## Layers and keys

- The first layer is at the back, and so is the first shape in a key.
- A layer has an `id` of its own, a `name` and `keys`. It can be `"hidden": true` or `"locked": true`. A hidden layer is not in the video either.
- A key is a drawing at frame `at`. It lists **everything** the layer shows, not only what changed, and stays until the next key. An empty `shapes` list shows nothing.
- Give things that move by themselves their own layer.

## Tweens

- `tween` on a key makes the frames between it and the **next** key: `linear`, `in` (starts slow, for falling), `out` (ends slow, for rising), `smooth` (both). Without it, the drawing holds and then jumps.
- **The same `id` in two keys is the same thing at two moments.** Place, size, turn, colours, outline and opacity change together. Keep ids the same, and never use one for something else.
- Shapes of a different kind turn into each other, such as a circle into a star. A shape with no partner fades in or out.
- Drawings from files move, turn and change size, but one file does not turn into another: that changes on the next key.

## Shapes

All have `id`, `kind`, `x`, `y`, `w`, `h`. Left out when not needed: `rot` (degrees clockwise around the middle), `fill`, `stroke` (outline colour), `width` (outline, 4 when left out), `opacity` (0 to 1).

- `blend` on any shape is how its colours meet what is behind it: `normal` (when left out), `multiply`, `screen`, `overlay`, `hard` (hard light), `darken`, `lighten`, `add`, `subtract`, `difference`. It does not tween: it changes on the next key.
- `rect` and `ellipse`: need nothing more. Without `fill` or `stroke` they cannot be seen.
- `path`: `points` such as `[[0,0],[50,80],[100,0]]`, counted from the shape's x and y. `"closed": true` joins the end to the start, `"smooth": true` makes a curve through the points.
- `art`: a drawing from an SVG file, stretched to the box: `"src":"library/hero/hero-idle.svg"`. Keep w and h in the proportions of its viewBox. `"flip": true` mirrors it, `skew` slants it in degrees, `"tint":"#ff0000","tinted":0.5` colours it halfway.

There are no text shapes, cameras, groups or nested clips yet. Do not invent fields for them. Lettering is drawn as paths.

## Captions and sound

- A caption shows from its frame until the next one. Empty text ends it.
- A sound starts at frame `at` and plays to its end. `"skip": 1.5` leaves out its first 1.5 seconds. WAV, MP3, OGG and FLAC play. There is no volume setting: change the file.
- Put a sound on the frame where the thing is seen to happen.

## Timing that looks right

- Contact is short: 2 or 3 frames of squash. Keep the area about the same: wider means flatter.
- Hold an important pose for at least 8 frames. Words need about a second for every three.
- Ease: things that fall speed up (`in`), things thrown up slow down (`out`). `linear` suits machines and scrolling.

Then follow `.agents/skills/check-your-work/SKILL.md`. Strobe writes the file in its own tidy form when the person saves, so line breaks may change.
