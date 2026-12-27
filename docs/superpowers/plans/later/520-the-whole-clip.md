# The rest of the Clip class: adding, removing, events, scenes
<!-- dangle: depends=515 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Everything in the tables "A clip" and "A scene" of `game-code.md` that 515 left out: `add`, `remove`, `depth`, `on`, `all`, `toScene`, `fromScene`, scene data, `restart`, and `game`.

Files: `crates/strobe-game/js/strobe.js`, `src/world.rs`, `src/host.rs`, new `tests/clip.rs`.

## add and remove

`this.add("Ball", { x, y, w, h, scale, turn, alpha, visible, depth, name, set: { label: "Hi" } })` gives the new object back.

- The name is the clip's path in `library/` without its ending: `"Ball"`, `"ui/Button"`. Unknown: "There is no clip Bal in library/. Did you mean Ball?"
- It lies in the clip or scene it was called on, in front of all layers, or sorted when `depth` is given. `World::add(holder, file, shape) -> Result<Id, String>` with a shape made of these values; without `w` and `h` it has its own size; `x`, `y` are its pivot's place. The clip's own drawing has no pivot of its own; give one with `pivot: [0.5, 1]`, for something that stands on its feet.
- `name` makes it reachable as `this.<name>`. A name that is taken replaces nothing: it is an error.
- **It is there at once.** The object is made and `start()` has run when `add` returns, as people expect from Flash (`attachMovie`). Its instances inside too. Its first `update` is in the same step if the walk has not passed it, else in the next one: gather the list of who is updated at the start of point 6, so that it is always the next one. That is easier to count on.
- The scene's timeline does not touch it. It stays until `remove()`, its holder goes, or the scene changes.
- More than 20,000 instances in a scene: "There are more than 20,000 clips in this scene. Is something added in every step?"

`remove()` works on added ones and on ones the timeline placed. The latter do not come back until the timeline takes them away and brings them again. It is gone at once for `all`, names and drawing; `onRemove()` runs once, inner before outer. Removing twice does nothing. A scene cannot be removed: "Use goto to leave a scene."

## Events

`on(event, fn)` returns a function that ends it. Events: `press`, `release`, `over`, `out`, `end`, `remove`, `arrive` (570), and any other name for the user's own, sent with `tell(event, …args)`. `on` for a pointer event, or a method `onPress` and the like, makes the node react (`World::listen`, 505); taking away the last one ends that. Order: the method first, then `on` in the order they were added. One added while the event runs is called from the next time on. All end when the clip goes. `press` and `release` get `{ x, y }` in the clip's own coordinates.

A function given to `on` by another clip that has gone meanwhile is not called: remember the clip whose method was running when `on` was called, and drop the listener when that one goes. This is the usual cause of trouble in Flash games.

## Finding and placing

- `all(name?)`: every instance inside, at every depth, as drawn; with a name only those of that clip; with a class (`all(Ball)`) those that are `instanceof` it. Goes over `World::children`, filtered in Rust by file so that 1,000 do not cross over one by one.
- `parent` of the scene is `null`.
- `toScene(x, y)` and `fromScene(x, y)` return `{ x, y }`, through every holder with its turn, size, slant and flip: `World::matrix(id) -> Transform`, kept until something above changes. A holder squeezed to nothing has no way back: `fromScene` then gives its middle.
- `depth`: a number, or `null` to go back into its place.
- `toFront()` and `toBack()` for added ones: among the added.

## Scenes

- `goto(name, data)` on the scene, or on any clip through `this.scene`. It happens at the end of the step (point 7): `onRemove` for all, then the new scene is built, and in the next step `start(data)` runs. `data` may be anything, also functions and objects of the old scene's plain values; objects of clips that are gone answer with their last values.
- Two `goto` in one step: the last one wins, with a line in the console.
- `this.data`, `restart()` (the same scene, the same data), `game.scene` (its name), `game.time` (seconds, counted in steps), `game.steps`, `game.pause()`, `game.resume()`, `game.paused`, `game.say(…)`; `console.log`, `warn` and `error` go the same way. While paused, buttons in an open menu react, nothing else moves and `update` is not called, except on clips inside that menu.
- Modules stay loaded over scenes, so what a file in `logic/` holds stays.
- An asked-for scene that is not packed or broken: an error in the console, and the game stays where it is.

## Tests (`tests/clip.rs`)

- A rain of clips: 5 added each step, each removes itself after 60; after 1,000 steps there are 300, and the numbers of `start` and `onRemove` fit.
- `add` with settings; its text setting reads back; `start` ran before `add` returned; `update` begins in the next step.
- Remove one that the timeline placed: it stays away; after the timeline took it and brought it back there is a new one.
- `on` ended inside its own call; a listener of a clip that went away; the user's own event.
- `toScene` of a turned clip in a stretched, flipped holder, compared with numbers worked out by hand, and `fromScene` of the result.
- `depth = y` for 50 clips moving up and down: the painted order fits at each step.
- `goto` with data, `restart`, a missing scene.
- Pause: the menu's button moves and works, the ball stands.
- `remove()` within `update` of its holder, of itself, and of one that comes later in the same step.
- An endless `add` gives the message.

## Left out

Keys, sound, collisions (535, 540), moving over time and waiting (522).

## When you are done

- Quick check while working: `cargo test -q -p strobe-game --features quick`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `cargo test -q -p strobe-game --features quick && scripts/test.sh`
