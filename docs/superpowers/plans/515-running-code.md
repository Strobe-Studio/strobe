# Running code: the Clip class in QuickJS
<!-- dangle: depends=510,061 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A game's TypeScript runs. A `Ball.ts` beside a clip becomes the class of every instance: `start`, `update(dt)`, frame calls and `onPress` are called, and `this.x`, `this.play("idle")`, `this.scene.ball.bounce()` work. In QuickJS, for programs, tests and the editor. Browsers follow in 525 with the same library.

Files: new `crates/strobe-game/js/strobe.js`, `crates/strobe-game/src/host.rs`, `src/quick.rs`; `src/lib.rs`, `src/world.rs`, `Cargo.toml`; new `crates/strobe-game/tests/code.rs`.

## The engine

```toml
[features]
quick = ["dep:rquickjs"]
[dependencies]
# nsh carries this engine too. Two builds of it in one program would clash, so this must be the version
# nsh uses (Cargo.toml of nsh-js, "rquickjs = { package = \"quickjs-jit\" …"). They change together.
rquickjs = { package = "quickjs-jit", version = "=0.15.3", default-features = false, features = ["std", "loader"], optional = true }
```

MIT, QuickJS-ng 0.18 inside, built with a C compiler (every Rust setup has one). Its Rust name is `rquickjs`, and its calls are those of `rquickjs` 0.14. Features must be the same as, or part of, what nsh turns on. Do not use its JIT. Features and version are those that 061 tried in the window. A player for browsers has its own engine and leaves the feature off.

Measured with it: 1,000 clips with a small `update`, two calls into Rust each, take 2.3 ms a step.

## One library for both engines

`js/strobe.js` is a plain JavaScript module that gets everything it can do from one object, `host`, and knows nothing about where it runs. It exports `function strobe(host)`, which returns `{ api, step, reload }`: `api` is what `import … from "strobe"` gives.

`host`:

| Call | Does |
|---|---|
| `num(id, prop)` and `setNum(id, prop, value)` | `World::get`, `set`. `prop` is the number in `Prop`. The fast way, for what is used in every step. |
| `ask(json)` | Everything else: a JSON text in, a JSON text out. `{"do":"play","id":4,"label":"squash","once":true}` gives `{"ok":null}` or `{"error":"…"}`, which the library throws as an `Error`. |
| `step()` | Moves the world on by one step with the input that waits, and gives its news as JSON. |
| `say(kind, text, where)` | A line for the console, or an error. |
| `classOf(file)` | The class for a clip or scene file, or `undefined`. |

In `host.rs`, engine-free: `pub fn ask(world: &mut World, text: &str) -> String`, a table by `do`: `play, stop, goto, child, children, value, set_value, about` (`about`: name, file, holder, names of its instances, settings with values, labels). Later plans add rows. Write the numbers of `Prop` into the start of `strobe.js` as one list, and a Rust test that compares it with the enum.

## The Clip class

`class Clip` in `strobe.js`. An object exists for a node from `new` to `gone`; `objects: Map<id, Clip>`. The library makes them, never the user: the id is passed on the side (a variable set right before `new Class()`), so a user's class needs no constructor. `new Ball()` by a user: "Use this.add(\"Ball\") to make one." 

- `x y w h scale turn alpha visible depth frame playing off`: getters and setters on the prototype. A setter refuses what is not a finite number: "x became NaN in library/Ball.ts:12." `visible`, `playing` and `off` take true and false.
- **Settings and named instances** are added to the object as getters (settings with setters too) before the class's own fields are set. An instance that appears later gets its getter then; one that is gone gives `undefined`.
- After `new`, look at the object's own fields: one that hides something of `Clip` (`x = 5;`) is an error: "library/Ball.ts sets x as a field. Set this.x in start() instead."
- `play(what, { once, then })`, `stop()`, `goto(what)`, `part`, `name`, `parent`, `scene` (the object of node 0).
- `Scene extends Clip`. Its `goto` with a scene's name tells `World` to change (505).
- `gameMath`, which 510 puts in the place of `Math`, is a copy of `Math` for now; 545 gives it a `random` that can be repeated.
- Frozen after set-up: `api`, `Clip.prototype`, so a game cannot break it for itself by accident.

## A step

`step(input)` in `strobe.js`, in the order written in `game-code.md`:

1. `news = host.step()`.
2. For button news: `onOver`, `onOut`, `onRelease`, `onPress` on the clip, if it has the method.
3. Objects for `new` (outer first), then `start(data)` for each in the same order; `gone` calls `onRemove()` and forgets the object. After that its getters still answer with the last values and its setters do nothing.
4. Frame calls and `press` calls: a method by name on the holder. None there: "The scene has no method land. Frame 13 of library/Ball.clip.json calls it."
5. `end`: `onEnd(label)`.
6. `update(dt)` on every object that has it, outer first; `dt` is `1 / step`. One that was removed in this step is left out.

Every call into the user's code goes through one function `run(clip, name, args)` with `try` and `catch`. An error is told through `host.say("error", message, stack)` once for the same place, that call is over, and the step goes on. The Rust side turns the stack (`at update (strobe:library/Ball:12:9)`) into `{ path: "library/Ball.ts", line, column, says }`.

An `async` method works, since both engines have promises: run waiting jobs at the end of each step (`Runtime::execute_pending_job`, at most 1,000). `setTimeout` does not exist; say so in the error: "setTimeout is not here, because a paused game would go on. Count time in update."

## quick.rs

```rust
pub struct Game { /* Runtime, Context, World, … */ }
impl Game {
    pub fn open(files: Box<dyn Files>, modules: Vec<(String, String)>, classes: BTreeMap<String, String>, scene: &str, step: u32) -> Result<Game, Trouble>;
    pub fn step(&mut self, input: Input) -> Vec<Out>;     // sounds, links, console lines, troubles
    pub fn world(&mut self) -> &mut World;
}
```

A resolver and a loader give the modules by their `strobe:` names and the library as `"strobe"`. All modules in `classes` and `logic/` are loaded at the start; an error there is a `Trouble` with its place. **Out of the code's reach:** no files, no network, no `eval` needed; remove `std` and `os` if the engine offers them. Limits: 256 MB of memory (`set_memory_limit`), 1 MB of stack, and an interrupt handler that stops a call after 2 seconds: "update in library/Ball.ts took longer than 2 seconds. Is there a loop that never ends?" In a published program the limit is 10 seconds.

`World` sits in an `Rc<RefCell<…>>` that the host functions share; never hold a borrow while calling into JavaScript.

## Tests (`tests/code.rs`)

Projects in memory, code given as TypeScript through `strobe-code` as a dev-dependency:

- The `Ball` of `game-code.md` without keys and touches: `start` once, `update` 60 times a second, `x` moves by `speed`; the `press` news calls `onPress`.
- `this.scene.ball.bounce()` from another clip; `this.eye.stop()`; a setting read and written; a wrong setting's message.
- A frame call, and one with a missing method.
- Order: three nested clips write their names in `start` and `update`; compare the whole list.
- An error in `update` gives path, line and column of the `.ts` file, once, and the other clips go on.
- `while (true) {}` ends after the limit (set it to 0.2 seconds in the test).
- A field called `x`; NaN; `new Ball()`; `setTimeout`.
- 100,000 rounds of making and forgetting objects: memory does not grow (`Runtime::memory_usage`).
- The same game twice for 1,000 steps: every place of every node is the same.
- With the feature off the crate builds; also for `wasm32-unknown-unknown` when that target is installed.

## Left out

`on`, `add`, `remove`, `depth` by code (520), keys, sound, collisions, tables, saving; browsers; types.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `cargo test -q -p strobe-game --features quick && scripts/test.sh`
