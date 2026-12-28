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
| A script that plays a level and checks it | `tests/level-1.play.yaml` |
| A test of the rules | `tests/score.test.ts` |
| A jump sound | `audio/jump.wav` |
| How that sound is cut, how loud and how high it is | `audio/jump.wav.yaml`, see below |
| The project's name, and settings for everyone in it | `strobe.yaml` in the top folder |
| A song as notes, and as a recording | `music/theme.mid`, `music/theme.ogg` |
| A map made of tiles, and the list of its tiles | `levels/hill.map.yaml`, `levels/meadow.tiles.csv` |
| Enemy health and speed | `data/enemies.csv` |
| A photo, or a video of a walk to learn from | `references/walk.mp4` |
| A picture you drew only to check your work | outside the project |

## Rules

- A scene names files from the project's top folder, with `/`: `library/hero/hero-idle.svg`. Never `../`, never a full path.
- Scenes never use files from `references/`. Copy what you need to `library/` or `audio/` first, if the person agrees.
- Clips lie only in `library/`. Drawings of a series have numbers at the end: `hero-run-1.svg`, `hero-run-2.svg`.
- Folders and files that start with a dot, `node_modules` and `target` are not shown in Strobe.
- Do not keep copies such as `hero-old.svg`. Ask before you delete what someone else made.

## How a sound plays

Never change or convert the original to make it quieter or shorter. Write this file: `audio/bounce.wav.yaml` beside `audio/bounce.wav`. It counts wherever the sound is used. Without it the sound plays as it is.

```yaml
strobe: 1
start: 0.02
end: 0.58
fadeIn: 0
fadeOut: 0.12
volume: 0.8
pitch: -2
vary: 0.05
```

| Field | Meaning | Left out |
|---|---|---|
| `start`, `end` | the part that plays, in seconds of the file | all of it |
| `fadeIn`, `fadeOut` | seconds, as heard; together at most as long as the sound | 0 |
| `volume` | 0 to 4 | 1 |
| `pitch` | half steps, -24 to 24; higher is also shorter, as on a tape | 0 |
| `vary` | 0 to 0.5: how much speed and volume differ each time, so ten steps are not the same step | 0 |

Write only what differs, and delete the file when nothing does. Strobe does not list it, and the next Play hears a change.

## Moving or renaming

1. Look for the old name everywhere: `grep -rn "hero-idle" scenes library logic tests docs`. A clip or scene takes its code file along, and a sound its `.yaml`.
2. Move the file, and change every place you found.
3. Run `strobe check`.
