---
name: documents
description: Use when writing or changing the game design document, or a page about a character, place or mechanic, in docs/.
---

# Documents

Documents are the person's direction, in Markdown. They are what everything else is made from, so keep them short and true. Do not change a decision in them unless you were asked to; suggest it instead. Adding what is missing, such as a new color in the art style, is fine: say so.

- `docs/game-design.md` is the overview: what it is, the story, how it plays, the missions, and a link to every other page.
- `docs/art-style.md` holds the look: colors, outlines, what to avoid.
- **One page for each character, place, mission and mechanic**, such as `docs/hero.md` and `docs/double-jump.md`. When a part of the overview grows past a few lines, move it to a page and link to it.
- **A fact lives in one place.** Numbers and lists that the game uses, or that are compared, sorted or balanced, go in a `.csv` in `data/`. The document names the file and does not repeat it. What explains or describes stays in the document, in a small table when that reads best.

## A character's page

```md
# Hero

State: in progress

Small, stubborn, always a bit late. Lives in the [[forest]] and can [[double-jump]].

## Looks

Blue coat, round head, short legs. Three heads tall.

> [!must]
> The scarf always trails behind.

> [!avoid]
> Realistic hands. Four fingers, no nails.

## Drawings

| File | Mark |
|---|---|
| library/hero/hero-idle.svg | Final |
| library/hero/hero-run-1.svg | Rough |
```

- `State:` is planned, in progress, playable or approved. Only the person sets approved.
- Marks are Reference, Rough and Final. Only the person sets Final, and Final drawings are left alone.
- A mechanic's page says what the player does, what happens, the numbers, and what can go wrong.

## Links and callouts

- `[[hero]]` links to `hero.md`, in any folder. Write the file's name, not the title: `[[double-jump]]`.
- Make the page when you link to it. `strobe check` reports links that lead nowhere.
- `> [!must]` is for what has to be true, and `> [!avoid]` for what must not happen. The words go on the lines below, each starting with `>`. Follow them before anything else on the page.
- Plain words, short sentences, one idea in each list item. Describe what is seen and felt, not how it is built.
