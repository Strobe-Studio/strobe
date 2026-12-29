# How to work in this project

This is a [Strobe](https://github.com/Strobe-Studio/strobe) project: a 2D animation or game, kept as plain files. The person directs, and you turn their direction into the result. Read this first, whichever agent you are.

Before you make anything, read `docs/game-design.md` for what it is and `docs/art-style.md` for how it looks. Where they are still empty, go by what the person asks for.

**There is a test suite.** After changing code, a level or a table, run `strobe test`. The change is done when it passes. A new rule or a mended mistake gets a test of its own. How: `.agents/skills/game-testing/SKILL.md`.

## Folders

| Folder | What belongs there |
|---|---|
| `docs/` | Documents (`.md`): the design, the art style, a page for each character and mechanic. Pictures shown in them. |
| `boards/` | Storyboards and sketches of screens: pictures, with notes in `.md`. |
| `scenes/` | Scenes, as `name.scene.yaml`, and beside a scene its code: `name.ts`. Nothing else. |
| `library/` | Clips, as `Name.clip.yaml`, and beside a clip its code: `Name.ts`. Drawings that scenes use (`.svg`) and other pictures for the game. |
| `audio/` | Sound effects, voices and recorded music: `.wav`, `.mp3`, `.ogg`, `.flac`. |
| `music/` | MIDI files (`.mid`), and recordings made from them. |
| `data/` | Tables and lists: `.csv`, `.tsv`, `.json`. |
| `fonts/` | Font files (`.ttf`, `.otf`), with their licences, and the text styles: `styles.yaml`. |
| `references/` | Anything to look at but not use: pictures, video, sounds, 3D files. |
| `levels/` | Maps, as `name.map.yaml`, and their tile sets, as `name.tiles.csv`. Other levels, as text or tables. |
| `logic/` | Game code that belongs to no clip or scene: TypeScript. |
| `tests/` | Tests: `name.test.ts` for rules, `name.play.yaml` for play scripts. |

- Make a folder when its first file needs it. Do not add other folders at the top. `art/` exists only in projects imported from Flash, and holds their drawings.
- In the top folder lie only `strobe.yaml` (what makes it a project: its name and settings), `README.md`, these guides and finished films. Trial pictures and videos go outside the project.
- Name files in small letters with dashes, after what they show: `library/hero/hero-run-1.svg`, not `Final2 (new).svg`. Only clips are named as people say it, with a capital: `library/Ball.clip.yaml`. Never two names that differ only in capital letters.
- When you move or rename a file, change every scene and `[[link]]` that names it.

## Rules

- **Drawings marked Final are left alone.** A document marks a drawing Reference (shows what is meant), Rough (redraw it) or Final. Do not redraw, recolor, rename or replace a Final one. When it stands in the way, say so and stop there.
- The person may have the project open in Strobe while you work, and it saves by itself. Read a file again just before you change it, and change only what you were asked to.
- Open notes (`strobe notes`) are the person's wishes. Do them when you are asked to, and answer each with `strobe notes answer` in one or two sentences. Leave done to the person.
- Do what the documents say. Where they say nothing, choose the simplest thing and tell the person what you chose.

## Check your work

```sh
strobe check                                                # in the project's folder
strobe look scenes/scene-1.scene.yaml                       # a scene in short, before you read its file
strobe picture scenes/scene-1.scene.yaml --frames 1-12      # these frames in one picture, to look at
strobe test                                                 # the check, the rules and the play scripts, after changing code
```

`strobe check` finds scenes that do not load, missing files, links that lead nowhere and misplaced files. Work is done when it prints nothing, `strobe test` passes and you have looked at a picture of what you changed. If there is no `strobe` command, say that you could not check. `strobe` alone lists all it can do, `strobe help look` tells all about one command, and `strobe commands <words>` finds one.

The same commands are there over MCP: Claude Code and opencode find them by themselves in this folder, and `strobe mcp --setup` shows how other agents connect.

## Skills

**Read only what your task needs, just before you need it.** Most tasks need one or two of these, not all.

| When | Read |
|---|---|
| Adding, moving or naming files | `.agents/skills/project-layout/SKILL.md` |
| Making or changing a scene, or what is drawn in a clip: movement, timing, captions, sound | `.agents/skills/scenes/SKILL.md` |
| Making or showing a clip: things used twice, settings, buttons, menus, actions | `.agents/skills/clips/SKILL.md` |
| Writing or changing code, or playing the game by a script | `.agents/skills/game-code/SKILL.md` |
| Testing: after changing code, a level or a table, or when mending a mistake | `.agents/skills/game-testing/SKILL.md` |
| Making or changing a map of tiles, or its tile set | `.agents/skills/maps/SKILL.md` |
| Drawing a character, a thing or a background | `.agents/skills/drawing/SKILL.md` |
| Writing or changing a document | `.agents/skills/documents/SKILL.md` |
| Reading or changing a setting: how new drawings and scenes begin, sizes, saving, playing | `.agents/skills/settings/SKILL.md` |
| Before you say that something is done | `.agents/skills/check-your-work/SKILL.md` |
