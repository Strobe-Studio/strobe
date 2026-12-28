---
name: game-testing
description: Use when changing anything in logic/, library/*.ts, scenes/*.ts, levels/ or data/ of a Strobe game, when mending a mistake, or before saying that a game works - what to test, how to write the test, and strobe test.
---

# Testing a game

`strobe test` in the project's folder does everything: `strobe check`, the rule tests and the play scripts. It says in a few lines what failed, in which file and line, what was expected and what came.

## What first

1. **Rules**, with rule tests: every sum, every way to win and to lose, what is not allowed, and that tables and levels are whole. They take milliseconds.
2. **One play script for each level and each screen:** it opens, the main thing can be done, it can be won.
3. **Pictures**, only of what must not move: `picture:` in a play script. Look at them.

## Make it testable

- Sums lie in `logic/` and know no clip. A clip asks them and shows what they say.
- Chance and tables come in as arguments, or from `strobe` (`random`, `table`, `data`). Nothing else of `strobe` works in a rule test.
- The state of a game is one plain object.

`logic/battle.ts`:

```ts
export const MOST = 10;
export const damage = (force: number, armour: boolean) => armour ? Math.round(force * 2 / 3) : force;

export const begin = (seed: number) => ({ seed, turn: 0, health: [MOST, MOST] });
type Battle = ReturnType<typeof begin>;

/** 1 to 3, and the next one each time. */
function roll(b: Battle) {
  b.seed = (b.seed * 48271) % 2147483647;
  return 1 + b.seed % 3;
}
export function hit(b: Battle) {
  const other = 1 - b.turn % 2;
  b.health[other] = Math.max(0, b.health[other] - damage(roll(b), false));
  b.turn += 1;
}
export const isOver = (b: Battle) => b.health.includes(0);
```

## Rule tests

Files that end in `.test.ts`, in `tests/` or `logic/`, written as for Node. Each test starts fresh, with the seed 1.

`tests/battle.test.ts`:

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { many } from "strobe/test";
import { MOST, begin, damage, hit, isOver } from "../logic/battle.ts";

test("armour takes off a third", () => assert.equal(damage(30, true), 20));

many("every battle ends, and health stays within its limits", 300, (seed) => {
  const b = begin(seed);
  while (!isOver(b)) {
    hit(b);
    assert.ok(b.health.every((h) => h >= 0 && h <= MOST), `turn ${b.turn}: health is ${b.health}`);
    assert.ok(b.turn < 100, "it does not end");
  }
});
```

| From | Names |
|---|---|
| `node:test` | `test` `it` `describe` `before` `after` `beforeEach` `afterEach`, with `.skip` and `.only` on the first three. Options: `skip` `only` `timeout` (milliseconds) |
| `node:assert/strict` | `ok` `equal` `notEqual` `deepEqual` `notDeepEqual` `match` `doesNotMatch` `throws` `doesNotThrow` `rejects` `fail` |
| `node:fs` | `readFileSync(new URL("../levels/hill.txt", import.meta.url), "utf8")`, only files of the project |
| `strobe/test` | `near(x, 0.5, 0.01)` for numbers with a fraction, `many` |

## Hundreds of games

`many(name, count, fn)` plays a game with each seed from 1 to `count`, on all processors, and `random.seed` is the seed as well. Say in it what must always hold: nobody stands in a wall, health is within its limits, every game ends. All games together may take 120 seconds; `many(name, count, { timeout: 300000 }, fn)` gives them more.

The answer names the smallest seed that failed and the command that plays only that one again. "Fails only after other games" means that a variable in `logic/` outlives a game: put it into the state.

`strobe/test` is not there in Node. For a file that is to run in both, write the loop by hand, with the seed in the message.

`tests/both.test.ts`:

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { begin, hit, isOver } from "../logic/battle.ts";

test("every battle ends", () => {
  for (let seed = 1; seed <= 300; seed++) {
    const b = begin(seed);
    while (!isOver(b)) { hit(b); assert.ok(b.turn < 100, `seed ${seed}, turn ${b.turn}`); }
  }
});
```

## Play scripts

All steps are in `.agents/skills/game-code/SKILL.md`.

`tests/level-1.play.yaml`:

```yaml
scene: level-1
steps:
  - wait: 1
  - expect: count(Coin) == 2
  - hold: [right]
    for: 60
  - expect: count(Coin) == 1
  - hold: [right]
    for: 60
  - until: scene == level-2
    most: 60
```

## Run them

```sh
strobe test                                     # everything
strobe test battle                              # only tests with this word in their path or name
strobe test --only rules                        # or check, or play
strobe test tests/battle.test.ts --seed 17      # only the game with this seed
strobe test --games 5000                        # more games than the file says
```

One line, and all is well. Otherwise each failure has its file and line, then what was expected and what came. "(from …)" is the line of the test when the error came from the game's code.

## Rules

- **A test that is worth something fails without the change.** For a mistake: write the test first, see it fail for the right reason, then mend. For a new rule: take the change out for a moment, or turn one number round, and see it fail. Say in your report that you saw it.
- **Mend the game, not the test.** Change a test only when the rule itself was meant to change: the person or a document says so. Say which test and why. Never make a tolerance larger, skip a test or take out an `assert` to get a pass.
- **Expected numbers come from the documents** in `docs/`, or from sums done by hand, not from what the code just printed.

## What a test cannot tell

Whether it is fun, whether it looks good, whether it is too hard, how it sounds. So also draw pictures of what you changed, look at them, and say what you saw. Say plainly what nobody has played or heard.
