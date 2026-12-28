# Testing a game

How a Strobe project is tested, by an agent or a person. Built by plans 565, 566, 564, 568 and 569.

## One command

`strobe test` in the project's folder does everything and answers in a few lines: what failed, in which file and line, what was expected and what came. Three kinds of test, from the quickest and surest to the slowest:

| Kind | File | For |
|---|---|---|
| **Rules** | `*.test.ts` in `tests/` or in `logic/` | Sums, turns, who wins, tables, levels. No scene and no picture |
| **Play** | `tests/*.play.yaml` | A level or a screen: press, walk, wait, expect |
| **Pictures** | `tests/pictures/` | What must not move. A kept picture and a small tolerance |

`strobe check` runs first, as part of it.

## Rule tests are written as for Node

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { damage } from "./rules.ts";

test("armour takes off a third", () => assert.equal(damage(30, "armour"), 20));
```

There is no testing language of our own. These two modules are in Node's own documentation, every agent knows them, and a file that uses only them runs in both: `strobe test` and `node --test`. Strobe needs no Node: it brings the few names itself. What Node does not have comes from `"strobe/test"`: `near`, and `many` for hundreds of games.

Tried with a real game: its 49 tests, written for Node, ran unchanged in the engine Strobe uses, with 60 lines of our own under them. 48 of them took 0.1 seconds together. Whole battles are slow in it: 150 ms each, about 20 times as long as in Node. So `many` uses all processors, and somebody who wants ten thousand games can let Node play the same file.

## Hundreds of games

`many("a battle ends", 300, (seed) => { … })` is one test that plays a game with each seed from 1 on, and `random.seed` is the seed too. What is decided about it:

- **The answer does not depend on the computer.** The seeds are shared out in pieces of 5 to 50, by their count alone, each piece in an engine of its own. After a failure the next game gets a new engine. All are played, but no more after 20 failures, and those are always the 20 with the smallest seeds.
- What stands around a test (`beforeEach` and so on) stands around each game.
- The time, 120 seconds or `timeout`, is for all games of one `many` together. A game that took at least half of it is told as a loop without end, with its seed; otherwise the answer says how many games were done.
- The smallest seed that failed is played once more by itself before it is told. If it passes then, a value in `logic/` outlives a game, and the answer says so.
- `--seed 17` plays that game of every `many` that was chosen and nothing else: no check, no play scripts. `--games 5000` plays more, and does not change the time.

## Rules that must hold

- **Each test starts fresh:** its own engine, the seed 1, nothing left from the test before.
- **The same every time.** A failure names its seed, and that seed alone shows it again.
- **Rules know no clip.** A game whose sums lie in `logic/` and take what they need as arguments can be tested in milliseconds; one whose sums lie in clips can only be played.
- **Nothing accepts itself.** A kept picture changes by one command that names it.
- A test may read the project's files and nothing else, and writes nothing.
- **Tests inform.** They never forbid saving, playing or keeping an agent's change.

## Agents know about it

- `AGENTS.md` in every project says it near the top; the skill `game-testing` says how. Its description names the moments that call it up.
- Projects made before get the skill and the rule with `strobe guides --add`, which never writes over a guide that is there. `strobe check` and `strobe test` have a note about it, which is no finding, when a project has code and its `AGENTS.md` does not name `strobe test`.
- `strobe test` is a tool over MCP as well, through the one list of commands (067, 068; 566 adds it), with a short answer.
- Strobe runs no tests by itself after an agent changed something: the agent does, because the guides tell it to. A person runs them in the window (569).

## What a test cannot tell

Whether it is fun, whether it looks good, whether it is too hard, how a sound sounds. The agent looks at pictures of what it changed, says what it saw, and says that nobody has played it when nobody has.

## Left out

Counting covered lines, changing the code to see whether a test notices, standing in for functions, tests in browsers, running tests at every change by itself while a person works.
