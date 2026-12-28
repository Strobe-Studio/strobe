# The first piece of a real game, playable
<!-- dangle: depends=591 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also plan 591 and its example.

> **By hand, with the person, not by dangle.** It needs the person's own files, which are not in this repository; they tell you the folder of the old game and where the new project goes. Do not start without both. **Nothing of that game goes into this repository**: no file, no name, no picture, no number that tells which game it is; not in tests, commit messages or this plan either. Never write into the old game's folder: it is the original.

## Goal

One battle of an old isometric tactics game, played in Strobe's Play tab with the old game's own drawings, movements, effects, sounds and numbers. It is the ground on which menus, soldier setup, experience, more missions and saving are built later, so its code and folders are made to stay.

Files: the project at the place the person names. In this repository only mendings, each with a small **made-up** test.

## Steps

1. **Import:** `strobe import-fla main.fla <project> --swf main.swf`. Write down the time, the notes with counts, how many clips have the maker's keys, how many names were proven, which choices were found. `strobe check` must be quiet.
2. **Names and choices:** fill `names.csv` and `choices.csv` for what this piece needs: one character with all movements from front and back, its clothes and guns, the tiles, the effects of a shot and a hit, the sounds. `--again`. Look at pictures of each beside the old game (Ruffle, a free player, if it can be had, else pictures from the person).
3. **One change everywhere:** change the colour of one body part and see it in every movement. If not, mend that first.
4. **The map:** one mission's level, read from the old scripts in `references/flash/scripts/` and written by hand, or by a small throw-away script, as `levels/<name>.map.yaml`, with its tiles as a tile set over the one tile clip, and its start places as places of a kind with a soldier as stand-in (942). Count: as many cells of each kind as the script has.
5. **The numbers:** the old list of guns as `data/guns.csv`, with column names worked out from the scripts that use them. What stays unknown is called `unknown_7` and noted, not guessed.
6. **The battle,** built like 591: choose, walk, see, shoot by the old formula (say in a comment which old script and line it comes from), damage number, health bar, death with its effect and sound, the enemy's turn, won and lost. The state in one plain object, rules in `logic/`, one mission in `data/` rather than in code.
7. **Play scripts** for walking, a shot at a fixed seed and a whole battle. Then the person plays it.

If more than a tenth of the clips this piece needs come out wrong, stop after step 3 and report which plan is missing (581 and 579 are the likely ones).

## In the report

In general words, without the game's name: the numbers of step 1; what was mended; what Strobe lacked, sorted by how much the rest of the game needs it; pictures only in the person's own folder.

## Left out

All other missions and lists (587, 589), menus, setup, experience, saving (547, 980), better graphics.

## When you are done

- Quick check while working: `cargo test -q`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".
