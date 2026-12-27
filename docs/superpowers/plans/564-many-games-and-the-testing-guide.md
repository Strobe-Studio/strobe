# Hundreds of games by the computer, and agents who know the tests
<!-- dangle: depends=566 -->

Read first: `AGENTS.md`, `docs/design/testing.md`, `docs/design/game-code.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `crates/strobe-code/src/tests.rs` (566), `crates/strobe-core/src/project.rs` (`GUIDES`, `STARTERS`), `crates/strobe-core/tests/examples.rs` and the whole template.

## Goal

A test can play a game's rules hundreds of times and names the seed that failed. And every agent that changes a game finds the tests without being told: by a rule in `AGENTS.md`, by the skill `game-testing`, in new projects and in older ones.

Files: `crates/strobe-game/js/test.js`, `crates/strobe-code/src/tests.rs`, `tests/testing.rs`; `crates/strobe-cli/src/main.rs`; `crates/strobe-core/src/project.rs`, `tests/examples.rs`; in the template `AGENTS.md`, new `.agents/skills/game-testing/SKILL.md`, `game-code` and `check-your-work`, new `tests/opens.play.json`; the copies in `examples/first-bounce`.

## many

```ts
import { many } from "strobe/test";

many("a battle ends and breaks no rule", 300, (seed) => {
  const b = begin("hill", seed);
  while (b.winner === null) { think(b); assert.deepEqual(problems(b), [], `turn ${b.turn}`); assert.ok(b.turn < 400); }
});
```

- One test. The function is called once for each seed from 1 to the count, with `random.seed` set to it as well. `many(name, count, { timeout }, fn)` too; the time is for all of them together, 120 seconds if left out.
- The seeds are shared out over all processors, in pieces, each piece in a `Runtime` of its own. A battle of a real game took 150 ms in this engine (measured), so 300 take 45 seconds on one processor and about 6 on eight. In the answer: "300 games in 6.2 seconds".
- All are played even when one fails, but no more after 20 failures. The answer has the count and the smallest seed: "3 of 300 failed. Seed 17: turn 12, expected [], came [\"a2 stands in a wall\"]. Again: strobe test tests/battles.test.ts --seed 17".
- `--seed 17` plays only that one, for every `many` among the chosen tests; other tests are left out. `--games 5000` plays more than the file says.
- **Before it is told, the smallest failing seed is played once more by itself** in a fresh `Runtime`. If it passes alone: "Seed 17 fails only after other games. Something in logic/ keeps a value from one game to the next."
- For a file that is to run in Node too, the skill shows the loop to write by hand: a `for` over seeds, the seed in the message.

## The rule in AGENTS.md

In the template, near the top, right after "Before you make anything …":

> **There is a test suite.** After changing code, a level or a table, run `strobe test`. The change is done when it passes. A new rule or a mended mistake gets a test of its own. How: `.agents/skills/game-testing/SKILL.md`.

And: a row in the skills table; `tests/` in the folder table ("Tests: `name.test.ts` for rules, `name.play.json` for play scripts"); `strobe test` under "Check your work". `CLAUDE.md` points to this file already.

## The skill game-testing

At most 150 lines. Its description, word for word, since agents choose by it alone:

> Use when changing anything in logic/, library/*.ts, scenes/*.ts, levels/ or data/ of a Strobe game, when mending a mistake, or before saying that a game works - what to test, how to write the test, and strobe test.

What it says:

1. **What first.** Rules, with rule tests: every sum, every way to win and lose, what is not allowed, that tables and levels are whole. Then one play script for each level and each screen: it opens, the main thing can be done, it can be won. Then pictures, only of what must not move.
2. **Make it testable.** Sums lie in `logic/` and know no clip. Chance and tables come in as arguments, or from `strobe`. The state of a game is one plain object.
3. **A test that is worth something fails without the change.** For a mistake: write the test first, see it fail for the right reason, then mend. For a new rule: take the change out for a moment, or turn one number round, and see it fail. Say in the report that you saw it.
4. **Mend the game, not the test.** A test may be changed only when the rule itself was meant to change: the person or a document says so. Say which test and why. Never make a tolerance larger, skip a test or take out an `assert` to get a pass.
5. **Expected numbers come from the design documents** or from sums done by hand, not from what the code just printed.
6. **Hundreds of games:** `many`, with what must always hold (nobody in a wall, health within its limits, every game ends), and the seed to do it again. The loop for Node.
7. **What a test cannot tell:** whether it is fun, whether it looks good, whether it is too hard, how it sounds. So also draw pictures of what you changed, look at them, and say what you saw. Say plainly what nobody has played or heard.
8. The names that exist (566's table in short), one rule test, one `many` and one play script in full, reading the answer, `--seed`, words to run only some.

`game-code` and `check-your-work` point to it; where they say `strobe check` and then `strobe play --all`, they now say `strobe test`.

## New projects

`strobe new` and New project in the window write `tests/opens.play.json`: opens `scene-1`, waits 30 steps, expects `scene == scene-1`. It passes from the first moment, and shows the form. Rule tests have no example file, since a new project has no `logic/` yet; the skill has one.

## Projects made before this

`strobe guides` says which guides a project lacks, and `strobe guides --add` puts them in:

- A guide file that is not there is written. One that is there is **never** written over; it is only named: "game-code is older or was changed: left as it is."
- `AGENTS.md`: when `strobe test` is not in it, the rule above is put in as a paragraph of its own, after the first paragraph under the title (at the end, if there is none). Nothing else in it changes, and doing it twice changes nothing. The answer shows the lines and where they went.
- No `tests/` folder is made and no `AGENTS.md` where there is none.
- `strobe test` and `strobe check` end with one line, a note and not a finding, when the project has code and its `AGENTS.md` does not name `strobe test`: "Agents here are not told about the tests. Run: strobe guides --add". It does not change the exit code, and it is not in `--json`'s findings.

If `crates/strobe-cli/src/tools.rs` is there (067), `guides` with `add` is an entry in `TOOLS` too.

765 later does this by itself for guides that nobody changed. Keep the words `strobe guides` and `--add`, since it builds on them.

## Tests

- `many`: all pass; seeds 17 and 40 fail; one that fails only because of a value kept in `logic/`; `--seed`; `--games`; a loop without end; the same answer with 1 and with 8 threads.
- **The guides are there and true:** a new project's `AGENTS.md` has the rule within its first 15 lines; the skill is in the table, and its description names `logic/`, `library/*.ts`, `scenes/*.ts`, `levels/`, `data/` and mending a mistake; every path named in `AGENTS.md` and the skill exists; every `strobe …` command in the template's code blocks is known to the program with its options (ask the program's own list, do not keep a second one).
- The skill's examples are taken out of it and run in a temporary project: they pass, and fail when the rule they test is turned round.
- A new project: `strobe test` passes.
- `strobe guides --add`: a project without the skill; an `AGENTS.md` that a person changed, byte for byte the same but for the paragraph; twice; without `AGENTS.md`; a changed skill stays.

## Left out

Making old guides new by itself, comparing changed ones (765); kept pictures (568); the tool `test` over MCP (566); tests after an agent's turn (740, 750); making a failing game smaller by itself.

## When you are done

- Quick check while working: `cargo test -q -p strobe-code -p strobe-core -p strobe-cli`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
