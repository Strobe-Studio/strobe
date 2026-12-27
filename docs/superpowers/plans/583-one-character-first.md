# Proof: change one part, and it changes in every movement
<!-- dangle: depends=578 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also plans 584, 585, 577 and 578 (perhaps in `done/`) and `crates/strobe-cli/src/flash/`.

## Goal

Show, before more is built on it, that the import gives what a remaster needs: **one** character made of parts comes in, one part is changed, and the change is there in all its movements. What stands in the way is mended here.

Files: new `crates/strobe-cli/tests/one_character.rs`; `crates/strobe-cli/src/flash/` where something is wrong; the test helpers of 577 (one bakes a movement into a `.swf`, one writes an older `.fla` with layers and keys).

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## The character

Made in the test, as a `.swf` as Flash publishes it, **every movement baked**, and the older `.fla` with its layers, keys and scripts beside it: body, head, arm, leg and hand, each a symbol of its own; only the character has an exported name. The arm is used twice, once mirrored; so is the leg. The hand holds one of five things by its frame, one of them nothing. Body, arm and leg have three sets of clothes by frame. Three movements, `idle`, `walk` and `shoot`, each a symbol written with 4 to 6 keys and then baked, and a character with a label for each that holds them. A script chooses the thing and the clothes. An effect with a shape tween and a fade stands beside it.

## What must be so

1. Import. Movements and parts have the names of the `.fla` without anyone's help. Set what is unsure in `choices.csv`, import again. Then there is **one** clip file for each part, and all three movements name it. No drawing of a part stands anywhere else in the project: go through all files and count.
2. Change the arm: another colour and a wider outline, saved into its one file through the ordinary editing commands. No other file changes.
3. Draw every frame of every movement before and after. In each frame where an arm is seen, the picture differs; and it differs **only** inside the box of the arms, two pixels around it. Both arms changed, the mirrored one as a mirror of the other.
4. Give the arm another **size** and pivot in its file, as a redrawn part would have: the shoulder stays at the same place in every frame, within 0.5 pixels. If today's format cannot do that, say in the report what an artist has to keep, and put that sentence into the `scenes` skill's part on clips.
5. Set the thing in the hand and the clothes on the character, once: right in every frame of the three movements, with no other change.
6. Replace the head by a PNG with its own size: in all movements.
7. `strobe check` is quiet. `walk` has exactly the maker's layers and keys; moving one key moves the arm in the frames up to its neighbours, and changes nothing of the other parts. Import a second time without the `.fla`: points 1 (with names from the list) to 6 hold as well.
8. The effect has two keys with a shape tween: read it from the file.

Pictures: a sheet of 3 movements by 6 frames, before and after, one above the other. Look at it.

## With a real one

If the person has named a `.swf`, with an older `.fla` if there is one, import it to a temporary folder, take **one** character and do 1, 2, 3, 5 and 7 with it. Report in general words only: which of the eight were not so and why, how many clips have the maker's own keys and how many were worked out from the frames, how many names were proven, and how many choices were sure and unsure. If there is none, say so.

## If it fails

Mend mistakes in the import. If the format or the player is in the way, do not work around it by copying parts: stop, and say in the report what is missing, with the smallest file that shows it. **576, 592 and all further import plans wait for this plan**; it is better to learn it now.

## Left out

Other symbols, scenes, sounds, a new character by an agent (588), a game (592).

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test one_character`.
- Every point under "What must be so" is a test and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
