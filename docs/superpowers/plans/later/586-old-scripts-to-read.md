# Old scripts as something to read
<!-- dangle: depends=583 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

The old game's scripts lie in the project as plain text, sorted like the library, with a short guide to who does what. An agent reads them to learn the rules and numbers. **They are never run and never translated by a program.** Where the source is missing but the `.swf` has the compiled class, a listing gives its names, methods and what each method uses. That is as far as it goes: this is **not** a decompiler.

Files: `crates/strobe-cli/src/flash/scripts.rs` (from 585), new `flash/listing.rs`; `flash/library.rs`; `main.rs`; new `crates/strobe-cli/tests/old_scripts.rs`.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## Where they go

```
references/flash/scripts/
  classes/game/Level.as            a source file, unchanged, by its package
  library/units/soldier/walk.as    what stood on the frames of that clip
  scenes/main.as
  left-over/S-87.as                from an older .fla: earlier saves (585)
  names/game/Soldier.as            from the compiled file: names and methods only
  decompiled/                      not made by us: see below
  README.md                        the guide
```

- `--as <folder>` (more than once): takes every `.as` file, by the `package` in it. Unchanged, comments too; only the text is made UTF-8. Folders of well-known libraries (`com/greensock`, `gs`, `fl`, `mx`, `org/flixel`, `com/adobe`) go to `classes/others/`.
- Scripts of an older `.fla` are there already (585), in the same folders. Leave them as they are and count them in the guide.
- Next to the clip in the window: the column `script` of `library.csv` (585) is filled for these too. In the Library's menu for a clip: **Old script**, when the row has one, opens it beside. Nothing more in the window.

**Old names of choices:** where 578 made a setting of a clip's frames, the guide has a table: clip, setting, and which frame number was which option, so a reader of `gotoAndStop(12)` finds the word. If the `.as` files come in only now, search them for the clips that `choices.csv` calls unsure and put what was found under `why`; change no clip.

## Names from the compiled file: listing.rs

For ActionScript 3, with `swf::avm2` (version 0.5 of the `swf` crate has the reader). Only for classes that no source file has. Written so that it reads like a source file:

```as
// Read from the compiled file: names only. The code itself is not here.
package game {
  public class Soldier extends IsoClip {                 // clip: library/units/soldier/Soldier
    public static const RANGE:int = 5;
    private var stance:String;
    public function walk(xt:int, yt:int):void
      // reads stance, RANGE. sets stance. calls gotoAndPlay, Pathfind.find. "walk", "idle", 0.5
    override public function get height():Number
      // …
```

- Constant pool, classes, traits, signatures, defaults, first values of constants. From `SymbolClass`: which clip.
- For each method, go through its instructions **once, from top to bottom**, with no stack: note every name that is read, set, called or made (`getproperty`, `setproperty`, `initproperty`, `callproperty`, `callpropvoid`, `constructprop`, `getlex`, `findpropstrict` only when nothing else follows), and every string and number, in the order they stand, equal ones once, at most 200.
- `addFrameScript(12, frame13)` in a constructor: `// frame 13` at that method. A method that is only `stop` and the like: 584's `calls`.
- **Whole texts are kept:** strings over 200 letters go to `references/flash/data/<class>-<n>.txt`, because levels, stories and tables hide there (587). XML that was written in the code is such a string.
- `--listing` writes the plain instructions as well, one to a line with their names filled in, as `names/game/Soldier.txt`: for the rare case that a number or an order matters.

For ActionScript 1 and 2, with `swf::avm1`: the instructions of each frame, clip and button as plain lines with their constants filled in (`push "hero", 5`, `callMethod "gotoAndPlay"`), and functions with name and parameters. No classes put together, no expressions. When an older `.fla` was read (585), only for frames and clips whose script was not found there; Flash's own components are left out.

Damaged or made unreadable on purpose: what can be read, a note, no panic. Names that are no words become `name_1`, the same everywhere.

**A decompiler's output beside it.** The listing is what the import makes. For a class that matters, a person may run a decompiler of their choice and put what it writes into `scripts/decompiled/`, or name its folder: `--decompiled <folder>` copies the `.as` files there, by package. We neither ship, start nor recommend one. These files are counted apart, the guide lists them **after** real sources, and each gets the first line `// Made by a decompiler: names of local variables and some conditions may be wrong.` The listing stays beside it. `--again` leaves the folder alone.

## The guide: README.md

Made by the import, at most 150 lines:

1. Language, number of files and lines, what is missing as source. If something is, one sentence: "If you have a decompiler, you may put its output into scripts/decompiled/."
2. **Start here:** in ActionScript 1 and 2, where most of a game often stands in one script on the main timeline, that script, with a list of its functions, each with line, length and who calls it. In ActionScript 3 the document class, then the ten classes that most others use, then the longest. One line each, with its first comment if it has one.
3. **Where things are,** found by words, with file and line: keys and mouse; every frame (`ENTER_FRAME`, `onEnterFrame`); levels and maps (`XML`, `split(`, arrays with many numbers; 587); places on the map (`tileSize`, `* 0.5`, `swapDepths`, `setChildIndex`, `sortOn`); moves over time (`Tween`); drawing by code (`BitmapData`, `beginFill`); saving (`SharedObject`); the internet.
4. **Numbers:** constants with names (`static const`; in ActionScript 1 and 2 a `var` on the main timeline with a plain number that is set only once), as a table in `references/flash/numbers.csv`: `class,name,value`. This is what a remake wants first. Whole lists of numbers, such as guns, are tables: 589.

## Tests

- Sources with a byte mark, in another encoding, two classes in one file, no package, a library folder.
- Made with `swf`'s writer: a class with each kind of trait and a method that calls, sets and makes; compared with text. A class whose source is there is not listed.
- A string of 5,000 letters goes to `data/`.
- `--decompiled`: copied by package with the first line, counted apart, still there after `--again`; the listing is there as well.
- Scripts of an older `.fla`, made with 585's helper, appear in the guide.
- ActionScript 2: a frame, a button, a function.
- 5,000 damaged pieces: no panic, each under 50 ms.
- The guide's part 3 finds each kind in a small sample.

## Left out

Putting loops, conditions and expressions back together. If a missing class turns out to matter, there is the listing with `--listing`, or what a decompiler of the person's gives; else a remake writes it anew. TypeScript (588), running anything.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test old_scripts`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
