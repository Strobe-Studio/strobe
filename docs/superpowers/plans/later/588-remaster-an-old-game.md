# The guide for making a new version of an old game
<!-- dangle: depends=589 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also the skills in `crates/strobe-core/template/.agents/skills/` and what 580 to 587 write into `references/flash/`.

## Goal

A skill that leads an agent of any make from imported material to a **new version**: remastered (the same game, better) or remixed (a new game from its parts). It builds from the library, the levels and the rules, with Strobe's own ways. It does not translate line by line.

Files: new `crates/strobe-core/template/.agents/skills/remaster/SKILL.md` and `flash-words.md` beside it; `crates/strobe-core/src/project.rs` (put into a project only by the imports); `crates/strobe-cli/src/flash/` (one line); new `crates/strobe-cli/tests/remaster.rs`.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## SKILL.md, at most 180 lines

**1. Learn the old game.** `references/flash/README.md`, `library.csv`, `numbers.csv`, then the classes under "Start here", not all of them. `strobe picture` of the main clips. Then write `docs/old-game.md`, two pages at most: what one does, the turn or the loop, the rules with their numbers, the screens, what was good and what was a nuisance. Not how the code was built.

**2. Agree on the new one.** `docs/game-design.md`: what stays, what changes, what goes; the look; the first piece that can be played. **Show it to the person and wait.** Remaster and remix differ here, and nowhere later:

| | Stays | Is free |
|---|---|---|
| Remaster | rules, levels, characters, feeling | drawing, screens, comfort, code |
| Remix | what the person names | everything else |

**3. Put the material in order.** Imported things are Rough unless the person says otherwise (the marks of plan 185). Tidy names once, at the beginning, with the Library's own rename. One Button clip with a `label` for all the old ones. Names first: fill in `names.csv` and `choices.csv` with the help of `pictures/names.png` and the scripts, and import again. Lists such as weapons and ranks become tables in `data/` (589), so that the person can turn them; single numbers are in `numbers.csv`. Levels into `levels/` (587).

**4. Build one piece that can be played,** from start to end: one level, one of each kind of thing. `strobe check`, a play script, a picture, after each step. Then show it. Only then more.

**5. Make it better.** Characters are clips made of parts: redraw a part once, and it is new in every movement. Change timing on the timeline. Keep labels: code asks for them.

**Old habits and what to do instead,** as pointers, not as a translation:

| The old game has | Build it as |
|---|---|
| a main class that changes frames for each screen | one scene for each screen, `this.scene.goto("level", { id })` |
| sums for tile places, sorting by depth, finding a path, tile classes | a map: `toScene`, `toTile`, `path`, `walk`; depth is done for you |
| a tween library with "when complete" functions | `await this.to({ x, y }, 0.5)`; three nested functions become three lines |
| actions that wait for an animation's last frame | `await unit.play…`: `unit.play("shoot", { once: true }); await unit.ended();` |
| a list of steps for a cut scene, run by a director class | one `async` method that reads like the story |
| events sent up through parents | call the scene: `this.scene.unitDied(this)` |
| `getDefinitionByName`, linkage names | `this.add("units/Soldier", …)`; names from a table are fine |
| `gun.gotoAndStop(12)`, clothes by frame number | a setting with named choices: `this.gun = "rifle"`. The import made them; `choices.csv` lists the unsure ones: settle those first |
| sums for "where can I go, whom can I hit" | `m.reach`, `m.sees`, `m.mark` |
| text fields set by code | a setting shown as `{score}` |
| a value for every frame at 24 a second | a value for each second, times `dt` |
| a shared object | `save` |
| levels as XML in a class | `levels/` |
| glow and shadow filters | drawn into the art, or left out: the look is new anyway |
| its own level editor, high scores on a server, adverts, links to old sites | leave out, and say so |

**When the old code matters:** for a formula (a hit, a rank, a price) read the method and take the sum over exactly, with a play script that proves one worked example. For behaviour, describe it in a sentence first, then write it new.

**Never:** copy a class into `library/` and change it until it runs; keep names such as `mc3`; bring over everything because it is there.

**Where the names are from:** class files that are missing are listed in `names/` with their methods. If `scripts/decompiled/` has the class, read it there: its numbers and calls are good, its conditions can be wrong, so check a formula with a worked example. If a class matters and is not there, tell the person that they may put a decompiler's output into that folder. Scripts from an older `.fla` do not say on which frame they stood; look at the clip's labels and what the script does. `left-over/` is from earlier saves: only when something is missing elsewhere. Do not guess what a method did beyond what its name, its strings and its callers say; ask, or decide anew.

## flash-words.md

At most 120 lines: ActionScript names an agent meets while reading and what they mean, for models that know little Flash: `gotoAndStop`, `_root`, `attachMovie`, `addChildAt`, `hitTestPoint`, `Vector.<int>`, E4X (`xml.a.@b`), `int(x)`, `x >> 1`, `as`, 1-based frames. Every Strobe name in both files must exist in `strobe.d.ts`: a test takes the code words from the tables and looks them up.

## Proving it

`tests/remaster.rs` makes a tiny old game: a baked `.swf` by 581's helper and its older `.fla` by 585's, in ActionScript 2, with a character of 4 parts and the labels `idle`, `walk`, `shoot`, tiles as the frames of one clip, a button, a dynamic text, a sound; one long script on the main timeline with two levels as nested arrays in a `switch`, a list of three guns, and rules (health, a hit chance); one clip whose script is only in the `.swf`.

1. The import, levels by a kept recipe, `strobe check` is quiet.
2. A small remix that **you** made by following only the skill, kept in `tests/remaster/` as the few files that differ: choose the unit, press a tile, it walks, it shoots, the target's health falls by the old formula, the text shows it.
3. A play script goes through it. Pictures; look at them.

While doing 2, write down where the skill left you guessing, and mend it. If you can start another agent, give it the project and one sentence from a person ("Make it night, and let me control two units"), see what it does, and mend the skill again. Tell in your report what you changed.

## Left out

Turning ActionScript into TypeScript by a program, playing the old game inside Strobe, comparing frame by frame, a real game (590).

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test remaster`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
