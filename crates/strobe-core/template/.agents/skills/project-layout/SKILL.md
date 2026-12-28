---
name: project-layout
description: Use when adding, moving, renaming or sorting files in a Strobe project.
---

# Where files go

The table of folders and the rules for names are in `AGENTS.md`. Folders inside those are yours to make: `library/hero/`, `audio/steps/`.

| You have | Put it in |
|---|---|
| A character's page | `docs/hero.md` |
| The drawings of that character | `library/hero/hero-idle.svg`, `library/hero/hero-run-1.svg` |
| Something used twice, or that moves inside itself | `library/Ball.clip.yaml` |
| A shot | `scenes/forest-chase.scene.yaml` |
| Code of a clip or scene, and code of no clip | `library/Ball.ts` beside `library/Ball.clip.yaml`, `logic/score.ts` |
| A script that plays a level and checks it | `tests/level-1.play.json` |
| A jump sound | `audio/jump.wav` |
| The project's name, and settings for everyone in it | `strobe.yaml` in the top folder |
| A song as notes, and as a recording | `music/theme.mid`, `music/theme.ogg` |
| Enemy health and speed | `data/enemies.csv` |
| A photo, or a video of a walk to learn from | `references/walk.mp4` |
| A picture you drew only to check your work | outside the project |

## Rules

- A scene names files from the project's top folder, with `/`: `library/hero/hero-idle.svg`. Never `../`, never a full path.
- Scenes never use files from `references/`. Copy what you need to `library/` or `audio/` first, if the person agrees.
- Clips lie only in `library/`. Drawings of a series have numbers at the end: `hero-run-1.svg`, `hero-run-2.svg`.
- Folders and files that start with a dot, `node_modules` and `target` are not shown in Strobe.
- Do not keep copies such as `hero-old.svg`. Ask before you delete what someone else made.

## Moving or renaming

1. Look for the old name everywhere: `grep -rn "hero-idle" scenes library logic tests docs`. A clip or scene takes its code file along.
2. Move the file, and change every place you found.
3. Run `strobe check`.
