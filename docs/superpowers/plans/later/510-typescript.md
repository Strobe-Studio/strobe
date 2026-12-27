# TypeScript to JavaScript, without Node
<!-- dangle: depends=505 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`crates/strobe-code` (AGPL-3.0-only): finds a project's code files, takes the types out, follows the imports, and gives JavaScript modules that a browser and QuickJS can run, with every error at the right line and column. No running yet, and no type checking (530).

Files: new `crates/strobe-code/Cargo.toml`, `src/lib.rs`, `src/strip.rs`, `src/modules.rs`, `tests/code.rs`; `crates/strobe-core/src/check.rs` (folders for code); `crates/strobe-core/template/AGENTS.md` and the `project-layout` skill (one line); `AGENTS.md`.

Dependencies, all Apache-2.0 and looked after by the same people: `swc_ts_fast_strip = "=62.0.0"`, `swc_common = { version = "28", features = ["sourcemap"] }`, `swc_ecma_parser`, `swc_ecma_ast` in the versions that `swc_ts_fast_strip` itself uses (see `cargo tree`). They change version often, so they are fixed exactly, and used in `strip.rs` and `modules.rs` only. They are never part of a player.

## Why this way

Taking types out and putting spaces in their place keeps every line and column. So no source maps are needed, and an error in a browser, in QuickJS or in the editor points into the user's own file. Tried: `private speed: number = 4;` becomes `        speed         = 4;`, in 0.2 ms.

## strip.rs

```rust
pub struct Wrong { pub path: String, pub line: u32, pub column: u32, pub says: String }   // from 1
pub fn strip(path: &str, source: &str) -> Result<String, Vec<Wrong>>
```

`swc_ts_fast_strip::operate(&cm, &handler, source, Options::default())` in strip-only mode, inside `GLOBALS.set(&Globals::new(), …)`. Collect its messages with an `Emitter` of our own, not from printed text. What it refuses, in our words:

| It meets | We say |
|---|---|
| `enum` | `enum` makes code of its own. Use a union of words: `type Mood = "calm" \| "angry"`. |
| `constructor(private x)` | Write the field above and set it in the constructor. |
| `namespace`, `import x = require()` | Use a file and `import`. |
| `<any>x` | Write `x as any`. |
| JSX, `.tsx` | Not known here. Pictures are clips. |
| anything else | its own message |

`.js` files are parsed too, so that mistakes are found, and passed on unchanged.

**Repeatable chance.** When the file uses `Math.random` (find it in the parsed code, not by searching text), add one line **at the end**: `import { gameMath as Math } from "strobe";`. Imports count from the start wherever they are written, so nothing moves. Not when the file declares its own `Math`.

## modules.rs

```rust
pub struct Module { pub name: String, pub code: String, pub needs: Vec<String> }
pub struct Program { pub modules: Vec<Module>, pub classes: BTreeMap<String, String>, pub wrong: Vec<Wrong> }
pub fn program(project: &Project) -> Program
```

1. **Which files:** `library/**/*.ts` and `scenes/*.ts` that lie beside a `.clip.json` or `.scene.json` of the same name (their class), everything in `logic/`, and what these import. `.d.ts` files, `*.test.ts` and folders beginning with a dot are left out.
2. **Names:** a module is called by its path without its ending: `library/Ball`.
3. **Imports:** `"strobe"` stays. `"./x"` and `"../logic/score"` are worked out from the file, with or without `.ts` or `.js`; a folder means its `index.ts`. The word in the code is replaced by the module's name with `strobe:` before it: `"strobe:logic/score"`. Both engines get this same text. Do it with the places the parser gives for `import`, `export … from` and `import("…")` with a plain word; the length changes only behind the word, on that line.
   - Something from a package (`"lodash"`): "Strobe has no packages. Put the code in logic/ and import it from there."
   - Not there: "./Bal does not exist. Did you mean ./Ball?" (nearest name, at most 2 letters different).
   - Outside the project: refused, as `Project::resolve` does.
4. **Order:** a module comes after what it needs. A ring of imports: browsers and QuickJS both know what to do with one, but our way of loading in a browser does not. So: "library/Ball and library/Paddle import each other. If it is only for types, write import type." `import type` is gone after stripping and does not count.
5. **classes:** clip or scene path to module name, for files with a `default` export that is a class. Beside a clip but no default class: "library/Ball.ts needs: export default class Ball extends Clip". The class's own name may differ; say nothing about it.

All mistakes of all files are gathered; one bad file does not hide another. Reading goes through `Project::read`. `program` for 100 files takes under 100 ms in a release build.

## Where code belongs

`check.rs` says today that `.ts` belongs in `logic/` only. New: in `logic/`, or in `library/` and `scenes/` beside a clip or scene of the same name. In `scenes/` or `library/` without one: "library/Bal.ts belongs to no clip. Code of its own goes in logic/." `strobe check` does not read the code itself yet; 530 does. Change the row for `logic/` and the lines for `scenes/` and `library/` in the template's table, and the copies in `examples/first-bounce` as `tests/examples.rs` expects.

## Tests (`tests/code.rs`)

- Line and column: a file with types on every line keeps each later word where it was (compare the places of all names that are left, by their column).
- Each row of the table, with line and column.
- Emoji and umlauts before a type in the same line do not move columns wrongly. State in the doc comment whether columns count characters or UTF-16 units: use UTF-16, as editors do.
- Imports: up, down, with `.ts`, an index, a ring, a ring only of types, missing with a near name, a package.
- `Math.random` in a string or comment adds nothing.
- `classes` for a clip in a folder: `library/ui/Button.clip.json` gives `library/ui/Button`.
- The result of a sample of 10 files parses as JavaScript (with the same parser, TypeScript off).
- `strobe check` for each place a file may lie.
- `cargo tree -p strobe-player`, `-p strobe-game` and `-p strobe-web` have no `swc`.

Say in your report how much larger `target/release/strobe` got (about 5 MB expected) and how long the build takes now.

## Left out

Running, type checking, shrinking code, packages, CSS or JSX, changing the user's files.

## When you are done

- Quick check while working: `cargo test -q -p strobe-code -p strobe-core`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
