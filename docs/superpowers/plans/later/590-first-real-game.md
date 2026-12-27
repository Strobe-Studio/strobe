# The first real game's material, checked
<!-- dangle: depends=588 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also the skill `remaster`.

> **Needs the user's own files, which are not in this repository.** The person tells you the folder. Do not start without it. **Nothing of that game goes into this repository**: no file, no name, no picture, no number that tells which game it is; not in tests, commit messages or this plan either. Never write into its folder: it is the original.

## Goal

One real, large, isometric ActionScript 2 game becomes a Strobe project with which an agent can begin a remaster, and the mistakes that only a real file shows are mended in the import. **The game does not have to be copied, and its level editor is not wanted at all.**

Known about it: the `.fla` is of the older kind: scripts, names, layers and keys are read from it (585, 577), all drawings come from the `.swf`, whose baked frames check the keys. Characters of named parts, each movement twice (from the front and from the back); things in the hand, clothes and tiles as frames of one clip; effects with shape tweens and fades; Flash's own components among the symbols. Nearly all code is one long script on the main timeline, with the levels as nested arrays in a function and guns, ranks and extras as lists of numbers. The person cares most for its artwork, effects and movements, and for its rules, guns and levels. Its fonts are not needed.

Files: `crates/strobe-cli/src/flash/` and `old_map.rs` where something is wrong, each mending with a small **made-up** test in the test files of 584 to 589. The project itself: at the place the person names, outside this repository; never into a folder that has something.

## Steps

1. **Import:** `strobe import-fla main.fla <project> --swf main.swf`. Write down time, sizes, and all notes with their counts: clips with the maker's own keys, in part, and worked out from the frames; names proven; choices sure and unsure. Every movement of the characters should be in the first group; look into each that is not. Aim: under 60 seconds, no crash, `strobe check` quiet. Then fill in what is left in `names.csv` and `choices.csv` for the characters, the guns, the tiles and the effects, and import again.
2. **Look:** a sheet of pictures of every clip in the library (`strobe picture`, 8 to a row), and go through it. For the 20 most used clips, every effect, and all movements of one character, compare with the `.swf` played in Ruffle, a free player, if it can be had; else ask the person for pictures. Sort what is wrong: ours and frequent (mend), ours and rare (note), not possible in Strobe (note).
3. **Parts:** open a character in the editor (`scripts/hidden.sh`), change the colour of one body part, and see it in every movement. This is what the import is for. If parts were flattened anywhere, mend that before anything else.
4. **Levels and lists:** recipes for all levels (587) and for guns, ranks and extras (589). Count: as many levels, cells, starting places and guns as the script has. Compare two with pictures of the old game: tiles, what is in front, where characters stand.
5. **Scripts:** the guide `references/flash/scripts/README.md`: do its first page and the list of functions give a stranger the idea of the game?
6. **A trial,** unless 592 has built it (then go on from there, and only check it against the skill): by the skill, one level in which a unit is chosen, walks on the map by `m.path`, shoots with the old formula, and an enemy falls. One day of an agent's work at most. It shows whether the material is enough. It is not the remaster: that begins with the person's wishes.
7. Publish the trial as one `.html` (460) and try it in the hidden browser of 430.

If more than a tenth of the clips come out wrong, or the levels fit no recipe, stop after step 4, and report what plan is missing.

## In the report

In general words, without the game's name: numbers of step 1; what was mended, what is left; what an agent missed in the material or in the skill; what Strobe itself lacked, sorted by how much a remaster would need it.

## Left out

The whole game, better graphics, the old level editor, high scores and adverts, a second game. Games with a newer `.fla` come after 582, in the same way.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
