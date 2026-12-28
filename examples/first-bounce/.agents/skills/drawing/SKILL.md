---
name: drawing
description: Use when drawing characters, things or backgrounds for a Strobe project, as SVG files or as shapes in a scene.
---

# Drawing

1. Read `docs/art-style.md`, and the page of the character or place. Use the colors listed there and no others. If one is missing, choose it, add it to the table and say so.
2. Look in `library/` for what is there already, and match its outline width and proportions.
3. Leave drawings that are marked Final as they are.

## Shapes, a file, or a clip?

- **Shapes in the scene** for simple things: a ball, a hill, a shadow. They can turn into one another.
- **An SVG file in `library/`** for one drawing with more than a few parts. A scene or clip shows it with `kind: art`.
- **A clip in `library/`** for anything that is there twice, moves inside itself or can be pressed. It may hold shapes and SVG files. See `.agents/skills/clips/SKILL.md`.
- A part that moves by itself, such as an arm, is a file of its own, drawn at the same scale as the rest.

## SVG that Strobe reads

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 160">
  <defs>
    <linearGradient id="body" gradientUnits="userSpaceOnUse" x1="0" y1="40" x2="0" y2="150">
      <stop offset="0" stop-color="#60a5fa"/>
      <stop offset="1" stop-color="#3b82f6"/>
    </linearGradient>
  </defs>
  <path d="M20 150C10 90 30 40 60 40S110 90 100 150Z" fill="url(#body)" stroke="#1f2430" stroke-width="4"/>
  <path d="M46 70A6 6 0 1 1 46 82A6 6 0 1 1 46 70Z" fill="#1f2430"/>
  <path d="M50 105Q60 115 74 105" fill="none" stroke="#1f2430" stroke-width="4"/>
</svg>
```

- A `viewBox` is needed. Fit it closely around the drawing, outline included.
- **Only `<path>` is drawn.** Circles, rectangles, text, pictures, masks and filters are skipped without a word. So are `transform`, `style`, `class`, `opacity`, and anything set on a `<g>`.
- Write `fill` and `stroke` on each path. No `fill` means black; write `fill="none"` for a line.
- Colors are `#rgb`, `#rrggbb`, or `#rrggbbaa` for see-through.
- Gradients are `linearGradient` or `radialGradient` with `gradientUnits="userSpaceOnUse"`.
- The first path is at the back.

## Looking clean

- Few points, placed where the direction changes. One smooth curve is better than ten short ones.
- One outline width through the whole project, as seen on screen: a file shown at half size needs lines twice as wide.
- Flat fills, at most one gradient or one shadow shape on a part. Light comes from the same side everywhere.
- Close the shapes that have a fill. Let parts overlap a little, so no gap shows when they move.
- A pose should be clear as a plain black shape.

Look at the result in a scene, as `.agents/skills/check-your-work/SKILL.md` says. SVG viewers draw things that Strobe skips.
