# Lines, outlines and brushes

What steps 156, 157, 166, 167, 170, 172 and 174 build. Where the mockup differs, this file wins.

## A line stays a line

A line, an outline and a brush stroke are the same thing in the file: a shape with `stroke` (its color) and `width`, and, when it is more than plain, one more part, `line`. Color, width, style and shape can be changed at any time, for one line or many together. Nothing is turned into a filled shape unless a person asks: with the brush's switch **Paint as shape**, or later with **Turn line into shape**.

```json
{"id":"shape-7","kind":"path","x":40,"y":60,"w":400,"h":120,"points":[[0,100],[50,0],[100,100]],"smooth":true,
 "stroke":"#22252b","width":12,
 "line":{"style":"ink","widths":[[0,0],[50,100],[100,0]],"end":"arrow"}}
```

A shape without `line` is drawn as always: solid, round ends, round corners, one width. Old files load and save unchanged, and `VERSION` stays 1.

| In `line` | Means | Left out |
|---|---|---|
| `style` | `solid dashed dotted pencil ink marker`, or a file in `brushes/` | `solid` |
| `widths` | `[place, width]` or `[place, width, "sharp"]`: both in percent, place from start (0) to end (100), width of `width` (0 to 400) | 100 all along; `ink` has thin ends of its own |
| `dash`, `dash_at` | lengths of line and gap in turn, and where it begins, in widths of the line | the style's own |
| `cap` | ends: `round flat square` | the style's own, mostly `round` |
| `join` | corners: `round sharp flat` | the style's own, mostly `round` |
| `start`, `end` | arrowheads: `arrow open dot bar` | none |
| `shown` | the part that is seen, `[0, 40]` in percent: a line that draws itself on | `[0, 100]` |
| `edge` | for closed shapes: `inside on outside` | `on` |
| `from` | where a closed outline starts, in percent | 0 |
| `sides` | looks of single sides | none |
| `redraw` | a new rough line every so many frames, for a boiling line | never: it stands still |

## Changing width

The list `widths` **is** the graph. The Width tool on the stage (U), the graph in Properties and the pen's pressure all write it, so they can never disagree. The line's width is a separate number: making the line thicker leaves the graph as it is.

- Between points the curve is smooth and never goes beyond them. A `sharp` point has straight sides. Two points at one place make a step.
- Ready-made: Even, Thin at both ends, Thick to thin, Swelling in the middle. Flip turns the list round. A shape saved under a name goes to `brushes/widths.json` and can be used on any line; using it copies its points, so changing it later does not change old lines.
- On a closed outline the first and last point stand at the same place. The curve runs through them without a break when they are equal; the editor keeps them equal. `from` moves the start.

## Outlines

Any shape can have one, with every line style. It follows the shape, because it is worked out from it.

- `edge` puts it inside, on or outside the edge.
- `sides` changes or leaves out one side: `[{"at":2,"none":true},{"at":0,"stroke":"#ef4444","width":2,"line":{"style":"dashed"}}]`. A rectangle's sides are 0 top, 1 right, 2 bottom, 3 left. Side n of a path goes from point n to the next; in a ring `"at":[ring, n]`. An ellipse has one side.
- **Separate the outline** makes it a line of its own above the shape, in every key, so it goes on moving the same way.

## The same everywhere

`strobe-player` turns lines into triangles itself, in one file of its own without other crates. The editor, videos, browsers and programs run it, so they show the same.

1. The line in the middle becomes short straight pieces. Places are added at each width point and often enough for the curve and the roughness.
2. Each place gets half its width. Each piece becomes two triangles; at each bend the outer side is filled with a fan, a point or a flat cut.
3. Triangles may lie over each other. A solid color does not show that. For a see-through line the triangles first mark the area and one plain area is drawn into it, so nothing gets darker where a line crosses itself.

Lyon has lines with changing width, and it was tried. It looks the same on ordinary curves, but where the width changes faster than the line goes on it leaves out most of the line: three quarters of a short, thick stroke. It also took about five times as long. So the player has its own.

**Roughness** comes from a fixed sum over the shape's `id` and the place on the line. It is the same on every run and every machine, and it does not flicker, because both keys of a tween have the same id. `redraw` asks for flicker.

## Tweens

Width, color, dashes, `shown` and roughness go over smoothly. Between two keys with the **same number** of width points each point travels to its partner. With **different numbers** both graphs are read at each place and mixed, which is exact at both keys. Ends, corners and arrowheads change at the second key.

## Own brushes

`brushes/Rough ink.brush.json` holds numbers, not pictures: roughness, thin ends, the nib's angle, dashes, how see-through. A line names the file in `style`. Changing the file changes every line that uses it.

## Left out for now

Brushes made from pictures (they come with the pixel tools), a color that changes along a line, text along a line.
