# Names from every sure source, and frames that are choices
<!-- dangle: depends=577 -->

Read first: `AGENTS.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `crates/strobe-cli/src/flash/` (584, 585, 577) and plan 060 (settings).

## Goal

A `.swf` keeps few names, and a clip that holds 50 things in 50 frames is of no use as a timeline. This plan gives symbols the names that can be **proven**, puts the rest into a list that a person or an agent fills in, and turns frames that were a choice into a setting with named choices. Then the import is run again and follows the lists.

Files: new `crates/strobe-cli/src/flash/names.rs`, `flash/choices.rs`; `flash/library.rs`, `flash/older.rs`, `main.rs`; `crates/strobe-core/src/project.rs`; new `crates/strobe-cli/tests/names_and_looks.rs`.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## Names: names.rs

In this order: what the maker wrote in the list, the exported name, a **proven** name from the older `.fla`, the instance's name, the number.

**The first proof is the placing** (577): a clip and a symbol that hold the same parts at the same places in every frame, or that stand at the same place in such a pair, are the same thing. In one real game this named all 28 movements of a character and its parts, 114 clips in all, where comparing words had proven 3; in three others about nine in ten clips. `from` is `fla`, `why` says how: "in walk_front, frame 1 to 15". Two symbols of one name get the stream's number behind, as in 585.

**The second, for clips without such a pair,** is words. For each symbol of the `.fla`, 585 has its stream: scripts and all strings. For each sprite of the `.swf`: its frame labels, its instance names, its number of frame scripts, and the words in their actions (constant pool and pushed strings of `swf::avm1`; for ActionScript 3 the names in the methods of `addFrameScript`). A sprite and a symbol **fit** when

1. every label and every instance name of the sprite is a string of the stream;
2. both have the same number of frame scripts;
3. every name and every text in the scripts, comments, local variables and the language's own words left out, is among the sprite's words, and the other way round.

The name is **proven** when they share at least 5 such facts, one of them from a script or a label, and **the sprite fits only this symbol and the symbol only this sprite.** A source text and compiled actions cannot be compared as such; words can. The same exported name on both sides is proof too. Drawings, sizes, the order in the file and similar names are never proof.

Words alone prove few: movements that exist twice, seen from the front and from the back, have the same parts and scripts, and each fits two symbols. That is not proven, but it is worth much to the reader:

`references/flash/names.csv`: `symbol,file,name,from,maybe,why`

```csv
symbol,file,name,from,maybe,why
40,library/Sprite 40.clip.json,,number,shoot_front / shoot_back,"8 parts, 1 script; fits both"
52,library/message.clip.json,message,fla,,"7 names, 1 script; fits only this"
61,library/walk_front.clip.json,walk_front,fla,,"in front, frame 2; same 14 parts in 15 frames"
```

- The maker or an agent writes into `name` (folders with `/` are allowed: `soldier/back/shoot`). `import-fla` and `import-swf` get `--again <project>`: it reads the lists and applies them, and touches nothing else. A rename moves the file and changes `src`, `set` and settings' defaults in every scene and clip that names it, also in files changed since; each file is read, changed and written with its stamp. Write it as `pub fn rename_clip(project, from, to) -> Result<Vec<String>, String>` in `strobe-core/src/project.rs` (all files are read and checked before the first is written); the Library (100) uses it later. `from` becomes `maker`. Such a name is never changed again by the import.
- Two rows with one name, a name `clip_path` refuses: said with the line's number; nothing is renamed until it is right.
- `references/flash/pictures/names.png`: all clips without a sure name, 8 in a row, each with its number and what it may be, at its middle frame. Whoever names them needs to see them.
- Scripts of 585 get their clip in `library.csv` when the name is proven or the maker gave it, and only then.

## Frames that are choices: choices.rs

Old games often use frames to choose a **look**: dozens of things in one hand clip, six sets of clothes for each part. Such a clip stands still, and code says `hand.gotoAndStop(12)`. It becomes **one clip with a setting of type `choice`** (060), and stays that one clip in every movement.

**Recognised** when all of these hold:

1. It has 2 frames or more, and nothing moves in it: no part has a tween, or changes its place or size from frame to frame.
2. It stands still: its first frame's script is `stop()`, or every frame's is, or some script stops it from outside.
3. Something chooses: a script has its instance name before `.gotoAndStop(`; or `gotoAndStop(` in its own frames with something else than a fixed number or label.
4. Nothing plays it: no `play()` or `gotoAndPlay(` on it.
5. No frame holds a clip that moves by itself. If one does, these are **states** (`idle`, `walk`): it stays a timeline with labels, for `unit.play("walk")`.

**Scripts** are searched as text, comments left out: those 585 found, and every `.as` file of `--as <folder>` (more than once; 586 brings the files themselves in). They are not understood, so a clip reached only through a variable is not found. Without any source: the actions in the `.swf`, where the instance name and `gotoAndStop` stand in the same script; that is weaker, so it counts as unsure.

**Unsure:** 1 holds and there are 2 frames or more that differ, and either 2 holds but 3 is not proven, or 3 holds but 2, 4 or 5 speaks against it. Then it stays a timeline, and is listed. An animation drawn frame by frame, with nothing that stops it or chooses, is not listed.

**The list,** `references/flash/choices.csv`, with the sure and the unsure ones: `clip,frames,choice,why,setting,options`. `choice` is `yes`, `no` or `unsure`; `why` says it in words ("hand.gotoAndStop in 3 places", "no script found that chooses"). The maker or an agent may change `choice`, `setting` and `options`; `--again` then follows the list. At the end of the import: "12 clips are choices. 3 more may be: look at references/flash/choices.csv."

**What it becomes:**

- One frame long. Each old key is a `group` with `"tie": { "show": "look=rifle" }`; all its layers go into the group, in their order. An old frame with nothing on it is an option too, since games use it for "empty hand". No change of the format is needed.
- Options in the order of the frames, named by the frame's label, else by the name of the only symbol on it, else `look-07` by the frame's number; two the same get the number behind. The setting is called `look`, its value is the first option.
- In `references/flash/library.csv` the clip's `frames` say which option each frame was (`1 none, 2 rifle, 3-4 knife`), so that a number in an old script can be looked up.

**In the clips that use it:**

- An instance that always shows one frame (a fixed `gotoAndStop` on it, or a graphic instance in a newer `.fla`, 582): `"set": { "look": "rifle" }`. A key that shows another one: another `set` in that key, with the same id. That is how an animation changes a face.
- An instance that code chooses for: the clip around it gets a setting with the same options, named after the **instance** (`gun`), and the instance `"tie": { "set.look": "gun" }`. The same in the clip around that one, and so on, up to those that stand in a scene or have a class name. So `soldier.gun = "rifle"` holds while it stands, walks and shoots.
- Parts with the same instance name and the same choice clip in several movements share one setting. The same name with another choice clip gets a number. Names that 060 refuses get `Look` behind them.
- Several parts whose options are the same (clothes for body, arms and legs) keep a setting each: whether they belong together is not for us to guess. The list says it: "body, armLeft and 4 more have the same 6 options". When the maker writes the same word under `setting` for them, they become one setting, `clothes`, that all parts follow.

**Never flatten:** no copies of a movement for each look, no pictures of a clip in place of the clip, no frame of a choice drawn into the clip around it.

Options with no name of their own can often be named from a table in the scripts whose rows have the same order (587, 589 show them): the list has room for that, the program does not guess it.

## Tests

- Names by placing, from 577's pairs: a character's parts and movements, front and back, all named. A pair beats what the words say.
- Names by words: a sprite and a symbol with 6 shared facts: proven. The same twice: both in `maybe`, none named. 4 facts: not proven. A word more on one side: does not fit. An exported name wins.
- A name written into the list, with a folder: file moved, scenes and clips follow, one of them changed by hand before. The next `--again` changes nothing. A name given twice: an error with both lines.
- Choices, each made in the test: a hand with 5 things, one of them nothing, chosen by a script, in three movements: one clip with five options, and `gun` on the character changes all three. Labels `idle` and `walk` that hold moving clips: stays labels. Eight frames drawn one by one: stays an animation, not listed. A still clip without a script that chooses: unsure; with `yes` in the list and `--again` it becomes a choice. Clothes for three parts, with one word under `setting`.
- Without a `.fla`: exported names, and choices from the actions as unsure.
- `strobe check` says nothing. By hand, with a real file: how many names were proven, how many had candidates, how many choices were sure. Look at `names.png`.

## Left out

Understanding scripts, comparing drawings, finding pairs (577), naming by a language model (an agent can do it with the list and the picture).

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test names_and_looks`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
