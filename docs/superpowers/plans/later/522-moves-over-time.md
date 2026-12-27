# Moving there over time, and waiting for it
<!-- dangle: depends=520 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Code says "go there in half a second, then do this", as Flash games did with small tween libraries: `await this.to({ x: 400, alpha: 0 }, 0.5)`. The same way of waiting works for timelines and for time.

Files: `crates/strobe-game/js/strobe.js`, `src/quick.rs` (only the waiting jobs), new `tests/over_time.rs`. No change in `World`.

## In code

```ts
async die() {
  this.play("fall", { once: true });
  await this.ended();                                    // the part has played to its end
  await this.to({ alpha: 0, y: this.y - 20 }, 0.5, { ease: "in" });
  this.remove();
}
throwAt(x: number, y: number) {
  this.to({ x, turn: 360 }, 1);                          // several at once
  this.to({ y: y - 80 }, 0.5, { ease: "out" }).then(() => this.to({ y }, 0.5, { ease: "in" }));
}
```

| | |
|---|---|
| `to(goal, seconds, { ease, wait })` | `goal`: any of `x y w h scale turn alpha`, `col row high` on a map (570), `volume` of a sound (535), and the clip's own settings and fields that are numbers. `wait`: seconds before it begins |
| `from(start, seconds, …)` | begins at `start` and ends where it is now |
| `wait(seconds)` | |
| `ended()` | when the part that plays with `once` ends; at once when nothing plays |
| `next("press")` | when that event (520) comes the next time; gives what the event gives |
| `halt()` | ends all its moves where they are; `halt("x")` only that one |

Each gives a promise. So `await`, `.then` and `Promise.all([a.to(…), b.to(…)])` work as people know them, and nothing new has to be learned for "one after the other" and "all together".

- **Ease:** `linear`, `in`, `out`, `in-out` (left out: `out`), the same with `-back` and `-bounce`, or a function from 0..1 to 0..1. The curves of the timeline's own tweens in `tween.rs` have the same names if there are any by then; look first.
- `turn` goes the way the numbers say: from 10 to 370 is one round. `{ short: true }` takes the shorter way.
- The start value is read when the move begins, after `wait`. The end value is exact in the last step, not nearly.
- **Two moves of one property:** the later one wins from its beginning; the earlier one is over for that property. Its promise still comes, when it would have, or at once if nothing of it is left. It gives `true` when it got there and `false` when it was replaced or halted. So a row of `await` never hangs because of a second move.
- **The clip goes, or the scene changes:** its moves and waits end and their promises **never** come. What follows an `await` in a clip that is gone does not run, which is what one wants. Such a promise is simply forgotten, and memory with it.
- `seconds` 0: there at the end of this step.
- Paused by `game.pause()`: all of them stand still, except in clips inside an open menu.
- A property moved by `to` belongs to the code from then on, as when code sets it.

## When

Moves are worked out at the start of point 6 of the step (`game-code.md`), before any `update`, in the order they were begun. So `update` sees the new place. Promises that are due are resolved after all `update`s, and what waits for them runs before the step ends.

**Both engines must do this at the same moment,** or the same input would not give the same game:

- QuickJS: after each step run waiting jobs until there are none (at most 10,000, then "Something waits for itself without end").
- Browser: waiting jobs run only when no code is on the stack. When `player.js` (525) runs several steps for one picture, it must let them run in between: go on through a `MessageChannel` message, not in a plain loop. A single step needs nothing. Write this into the comment of `step`, since 525 builds on it.

Errors after an `await` are told with file and line like all others: listen for promises that fail with nobody catching (`set_host_promise_rejection_tracker` in QuickJS, `unhandledrejection` in browsers).

Everything is in `strobe.js`: one list of moves for the scene, plain objects, no `Map` for each clip. 1,000 moves at once: under 1 ms a step in QuickJS, printed.

## Tests

- `x` from 0 to 100 in half a second, linear, 60 steps a second: 50 after 15 steps, exactly 100 after 30, then nothing changes.
- Each ease begins at 0 and ends at 1.
- `await` twice in a row: the second move begins in the step in which the first ends, no step is lost, and the sum fits after ten in a row.
- Replaced, halted, clip removed in the middle, scene changed: what runs after `await` and what does not.
- `Promise.all` over 20 clips. `ended()` with `then`, and when nothing plays. `next("press")`.
- A number setting that a shape is tied to (a health bar): the shape follows.
- An error after `await`: file and line of the `.ts`.
- 100,000 moves begun and ended: memory does not grow.
- Two runs are equal.

## Left out

Moves along a path (570 has `walk`), springs, a timeline made in code, colours. Moves that a person draws belong on the timeline.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
