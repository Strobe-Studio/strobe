# strobe test: one command, and tests for rules
<!-- dangle: depends=545 -->

Read first: `AGENTS.md`, `docs/design/testing.md`, `docs/design/game-code.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also plans 510, 515, 545 and 565 (perhaps in `done/`), `crates/strobe-code/src`, `crates/strobe-game/src/quick.rs`.

## Goal

`strobe test` runs `strobe check`, the rule tests and the play scripts of a project, and prints one short answer. Rule tests are TypeScript files that run in Strobe's own engine, without Node and without a scene.

Files: new `crates/strobe-code/src/tests.rs`, `src/modules.rs` (one more way in), new `tests/testing.rs`; new `crates/strobe-game/js/test.js`, `src/quick.rs`; `crates/strobe-cli/src/main.rs`, `src/tools.rs` if it is there, new `tests/testing.rs`; `crates/strobe-core/src/check.rs`; `README.md`.

## Where tests lie

`*.test.ts` anywhere in `tests/` or `logic/`. In `tests/` other `.ts` files are not allowed; a helper is called `help.test.ts`. `check.rs`: elsewhere "library/Ball.test.ts belongs in tests/." The game never loads them: `program` (510) leaves them out already. Add `pub fn with_tests(project) -> Program`, which has them too.

## What a test file may import

Files of the project, `"strobe"` and `"strobe/test"`, and in test files only these modules of Node, brought by `js/test.js`:

| Module | Names |
|---|---|
| `node:test` | `test`, `it`, `describe`, `before`, `after`, `beforeEach`, `afterEach`; `test(name, options, fn)` with `skip`, `only`, `timeout`; `test.skip`, `test.only`; `fn` may be `async` |
| `node:assert/strict`, `node:assert` | the default export, itself a function, and by name: `ok`, `equal`, `notEqual`, `deepEqual`, `notDeepEqual`, `strictEqual`, `deepStrictEqual`, `match`, `doesNotMatch`, `throws`, `doesNotThrow`, `rejects`, `fail` |
| `node:fs` | `readFileSync(path or URL, "utf8")` only |

- `node:assert` here is always the strict one; the loose one is not offered.
- As in Node: `Object.is` for single values; `deepEqual` compares prototypes, own keys (`{ a: undefined }` is not `{}`), lists with their length, `Map`, `Set`, `Date` and rings. `throws` takes a class, a regular expression against `String(error)`, a function or an object. A last `message` everywhere.
- Anything else: "node:test's mock is not here. These are: test, describe, …", with the place.
- `readFileSync` reads the project's text files through `Files::text` (545) and nothing outside. `import.meta.url` is `file:///logic/tests/help.test.ts`, counted from the project's folder, never the real path. `URL` exists in tests, for `file:` only: `new URL("../../", import.meta.url)` and a second one on top of it must work, since tests for Node find their files that way.
- `"strobe/test"` has `near(actual, expected, by = 0.001)`. 564 adds `many`.
- `"strobe"` without a scene: `table`, `data`, `random` and `gameMath` work. `Clip` and `Scene` can be named, so that a file that holds a class loads; making one, `game`, `keys` and the like say "There is no game in a rule test. Use a play script."

**This form was tried:** the 49 tests of a real game, written for Node, ran unchanged with `quickjs-jit` 0.15.3 and a small stand-in for these modules. A runtime with 8 files loaded in 8 ms.

## How they run

1. Types are taken out once, for all files.
2. Each file is loaded once to learn its tests (names, options, line of each `test(…)`). `test()` only notes them and gives a promise that is there at once, so `await test(…)` at the top does not hang. An error while loading is a failure of the file. A file without tests is a helper: say nothing.
3. **Each test runs in a `Runtime` of its own:** the file is loaded again there and only that one test is called, with its `before`, `beforeEach` and so on. The seed is 1. So no test can lean on another. Several at once, one thread for each processor.
4. Limits: 256 MB, and 120 seconds for each test unless its `timeout` says otherwise: "longer than 120 seconds. Is there a loop that never ends?" Whole games are slow here, so do not take the 2 seconds of 515.

Then the play scripts (565), as `strobe play --all` does.

**The place of a failure** is the line in the test file where the call that failed stands, also when it went through a helper. When the error came from the game's code, that place comes first and the test's line after it.

## The command

`strobe test [folder] [words…]`. Words choose files and tests by a part of their path or name.

```
strobe check: 1 finding
  scenes/a.scene.json: uses audio/hit.wav, which does not exist
Rules: 49 tests, 2 failed
  logic/tests/rules.test.ts:41  each part of the chance to hit
    expected 68, came 58
  logic/shooting.ts:88  a burst empties the magazine
    s.guns is undefined   (from logic/tests/rules.test.ts:97)
Play: 4 scripts, 1 failed
  tests/won.play.json:12  step 8  expect hero.health == 70   it is 40
4 things to mend. 1.3 seconds.
```

All well: one line, "49 rule tests and 4 play scripts passed in 1.3 seconds." For lists and objects show the first place that differs and at most 200 letters: "at [2].health: expected 70, came 55". What the code printed is shown only for a test that failed, at most 10 lines.

- `--only check|rules|play`, `--json` (`{ ok, check, rules: { count, failed: [{path,line,name,expected,came,says}], skipped }, play, seconds }`), `--seconds 300` for the limit.
- The order in the answer is always the same: by path, then line.
- Exit code 0; 1 for anything to mend; 2 when it could not start. `only` is told in the sum: "3 of 49, because of test.only". Skipped ones are counted.
- No tests at all: "This project has no tests yet." and the code of `check`.
- Play scripts whose `picture` step needs a graphics card where there is none: that script is told as not run, and counts as a thing to mend.

**As a tool.** If `crates/strobe-cli/src/tools.rs` is there (067), add `test` to `TOOLS`, with `front: true`, `changes: false` and the input `words`, `only`, `seed`; then MCP has it too. An agent reads its answer after every change, so it is short: all well is one line; else the sum and at most 10 failures of at most 4 lines each, then "and 12 more. Choose with words." `data` has all of them. 120 seconds at most, and then it says what did not run. Its `about`: "Run the project's tests. Do this after changing code, a level or a table." A failed test is an ordinary answer, not an error. Add "run `strobe_test` after changing code, a level or a table" to the instructions in `mcp.rs`. If there is no such list, leave this out and say so.

`tests.rs`: `pub fn run(project: &Project, what: &What, told: &mut dyn FnMut(&Progress)) -> Tested`, and a way to stop it from outside. The window (569) and agents (740) use this; no printing in it.

## Tests

- Projects in a temporary folder: each name of the table, right and wrong. For 40 pairs of values `deepEqual` says what Node says: work the answers out with Node once, by hand, and write them into the test. **The gate itself must not need Node.**
- A helper that reads a table by `import.meta.url` as above; a path with `..` out of the project is refused; so is `node:child_process`.
- Two tests where the first changes a value in `logic/`: the second sees the old one. Two that use `random`: the same numbers.
- The place: directly, through a helper, in the game's code, in an `async` test after an `await`, while loading, in `beforeEach`.
- A loop without end with `timeout: 200`; the others still run. `only`, `skip`, words, no tests, a file that does not parse.
- `table("guns")`; `new Ball()` and `keys.down` give the sentence above.
- The same project 10 times: the same answer apart from the time. `--json` against a kept text.
- The tool, if there is a list: 30 failing tests give under 60 lines and 30 in `data`; all passing gives one line.
- 100 small tests in under 2 seconds in a release build. Print it.

## Left out

`many`, the guides and the example in new projects (564), kept pictures (568), the window (569), types for test files (530), standing in for functions, counting covered lines, running when a file changes.

## When you are done

- Quick check while working: `cargo test -q -p strobe-code -p strobe-cli --test testing`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
