# Game code

What plans 500 to 592 build. It fills in "Code", "Settings" and "Buttons" of `library.md`; where a detail differs, this file wins. Clips and settings (020 to 060) come first. What a first game needs of this is built before everything else, in the order that `docs/superpowers/plans/README.md` gives.

## The idea, for someone who knows Flash

| Flash | Strobe |
|---|---|
| Code on a frame | The frame holds a name, the code is in the clip's file |
| `onClipEvent(enterFrame)` | `update(dt)` |
| `gotoAndPlay("run")`, `gotoAndStop(3)` | `play("run")`, `goto(3)` |
| `_root.ball.bounce()` | `this.scene.ball.bounce()` |
| `attachMovie("Ball", ...)` | `this.add("Ball", { x, y })` |
| `swapDepths` | `depth` |
| `hitTest` | `touches` |
| a tween library, `onComplete` | `await this.to({ x, y }, 0.5)` |
| `SharedObject` | `save` |

One file beside each clip or scene that needs one: `library/Ball.ts` next to `library/Ball.clip.yaml`, `scenes/level-1.ts` next to `scenes/level-1.scene.yaml`. Code that belongs to no clip goes in `logic/`. A clip without a file is a plain `Clip`.

```ts
import { Clip, keys } from "strobe";

export default class Ball extends Clip<"Ball"> {
  speed = 240;                                   // your own values

  start() { this.play("idle"); }                 // once, when it appears
  update(dt: number) {                           // every step
    if (keys.down("right")) this.x += this.speed * dt;
    if (this.touches(this.scene.wall)) this.bounce();
  }
  onPress() { this.bounce(); }
  bounce() { this.play("squash", { once: true, then: "idle" }); this.sound("bounce"); }
}
```

`<"Ball">` tells the editor which clip this is. Then `this.eye`, `this.label` and `this.play("sqash")` are checked while typing. Leaving it out works too, with less help. (Tried with TypeScript 7: a wrong name gives "Property 'bonce' does not exist on type 'Ball'. Did you mean 'bounce'?" in 0.06 seconds.)

## A clip

| | |
|---|---|
| Place | `x` `y`: where its **pivot** is, in what holds it. The middle, unless the drawing says otherwise, so a turning thing turns around the point you move. `w` `h` `scale` `turn` (degrees). |
| Look | `alpha` (0 to 1), `visible`, `depth` |
| Timeline | `play()` goes on from here. `play("run")` plays that label's part, up to the next label, round and round; with `{ once: true, then: "idle" }` it plays once and goes on to another. `play(12)` jumps to a frame and goes on. `stop()`. `goto("run")` and `goto(12)` go there and stand still. `frame`, `part` (the label it is in), `playing`. |
| Family | `scene`, `parent`, and each named instance inside it by name |
| Settings | Each by name: `button.label = "Resume"`. Setting one redraws; a value of the wrong type is an error that names the line. |
| New ones | `add("Ball", { x, y, depth, set: { label: "Hi" } })` puts one inside this one and gives it back. Also `w h scale turn alpha visible name`, and `pivot: [0.5, 1]` for something that stands on its feet. `start()` has run by then, and `update` begins in the next step at the latest. It stays until `remove()`, whatever the timeline does. `toFront()` and `toBack()` order those that were added. |
| Asking | `touches(other)`, `contains(x, y)`, `all("Enemy")` (every one inside), `toScene(x, y)`, `fromScene(x, y)` |
| Moving with walls | `move(dx, dy, walls)` moves until something is in the way, and says what and on which side |
| Over time | `await this.to({ x: 400, alpha: 0 }, 0.5)` goes there in half a second, and `from` comes from there. `await this.wait(1)`, `await this.ended()` (the part has played), `await this.next("press")`, `halt()`. See "Over time". |
| Events | `on("press", fn)` gives back a function that ends it. Methods do the same: `onPress`, `onRelease`, `onOver`, `onOut`, `onEnd`, `onRemove`. `press` and `release` get `{ x, y }` in the clip's own coordinates. `tell("hit", 3)` sends an event of your own, to `onHit` and to those who listen. |
| Sound | `sound("bounce", { volume, pan, speed, loop })` gives back a sound with `stop(0.2)`, `volume`, `playing` and `to({ volume: 0 }, 1)`. See "Sounds" |
| Buttons | `off = true` switches it off |

A setting or an instance may not take one of these names. `strobe check` says so.

**Who moves it, the timeline or the code?** The timeline, until code sets that property. From then on it belongs to the code, for that instance, until the instance goes away. So code can set `x` while the timeline still turns it.

**What stays.** An instance keeps its state as long as the same shape id with the same clip is on the stage. When the timeline takes it away it is removed; when it comes back it is a new one.

**Removed by code.** One that the timeline placed stays away until the timeline takes it away and brings it again.

**Who listens.** `on` belongs to the clip whose method the game called (`start`, `update`, an event), and ends when that clip goes. In code after an `await` nobody is known, so end it yourself.

**Depth.** `null` gives a thing back its place. Things on a layer are drawn in their order. Those with a `depth` are sorted by it among all that have one in the same holder, small numbers at the back, and drawn where the first of them would be. For a game seen from the side of the map: `this.depth = this.y`. Maps sort their own tiles and characters (`maps.md`).

## Over time

```ts
async die() {
  this.play("fall", { once: true });
  await this.ended();
  await this.to({ alpha: 0, y: this.y - 20 }, 0.5, { ease: "in" });
  this.remove();
}
```

- `to(goal, seconds, { ease, wait, short })` moves `x y w h scale turn alpha` and the clip's own settings and fields that are numbers. `from(start, seconds, …)` begins at `start` and ends where it is when it is called. `wait` is in seconds; the move reads or sets its start when it begins. `seconds` 0 is there at once.
- **Ease:** `linear`, `in`, `out` (when left out), `in-out`, each but the first also with `-back` and `-bounce`, or a function from 0..1 to 0..1. `in-out` is what a timeline calls `smooth`, and that name works too. A setting with a `min` or `max` stays where it is while a curve is beyond it.
- `turn` goes as the numbers say, from 10 to 370 once around. With `{ short: true }` it takes the shorter way.
- **Two moves of one number:** the later one takes over when it begins. The promise of the other one comes when it would have, or at once if nothing of it is left. It gives `true` when it got there and `false` when it was replaced or ended by `halt()` or `halt("x")`. `scale` and `w` or `h` are the same number here.
- `ended()` comes when a part that plays once is over, at once when nothing plays. When another part is played before that, it waits for the end of that one. `next("hit")` gives the first thing that the event gives.
- **When the clip goes or the scene changes,** its moves end, and what waits for them never goes on. So it is for the clip whose method asked another one, as with `on`.
- Moves go on at the start of point 6 of the step, in the order in which they were asked for, so `update` sees the new place. Promises come after all `update`s, one by one, and what waits for them runs before the step ends. One that is asked for there goes on in the next step and loses nothing, not even part of a step.
- Paused, all of it stands still but in an open menu.
- A step runs at most 10,000 waiting jobs. More are an error: something waits for itself.

## A scene

`class Level1 extends Scene<"level-1">`. It is a clip with more:

- `this.goto("level-2", { lives: 3 })` changes to another scene at the end of the step, and that one gets the object in `start(data)`. A label of this scene with the same name wins, and `strobe check` warns.
- Two in one step: the last one counts, and the console says so. A scene that is not there leaves the old one open.
- `this.data` is what it was given. `this.restart()`. Values that outlive a scene are plain variables in a file in `logic/`.
- `"menu": true` on a scene or a clip: arrow keys and a gamepad's cross move between its buttons, and the first one starts chosen. Buttons behind an open menu do not react.

## Without code

Four things that need no file. Each is one of the same actions:

```json
{ "call": "land" }   { "goto": "level-1" }   { "play": "open" }   { "stop": true }   { "sound": "click" }   { "link": "https://example.com" }
```

- **On a frame:** `"calls": [{ "at": 13, "call": "land" }, { "at": 24, "stop": true }]` in the scene or clip file. The timeline shows the name.
- **On an instance:** `"press": { "goto": "level-1" }`. `call` calls a method of the scene or clip that holds the button.

## Buttons

A clip with the label `up` is a button. The player moves it between `up`, `over`, `down` and `off` by itself, plays the part between two labels, and leaves out states it does not have. A layer called `hit` sets the area and is never drawn. A button may hold anything, moving clips and other clips with settings too.

- It holds code like every clip (`library/Button.ts`), for what all of them do.
- What one of them does is on the scene: `this.playButton.on("press", ...)`, or `press` on the instance.
- A press is down and up on the same button. A finger that slides off lets go without pressing.
- Tab chooses the next button; Enter, Space or a gamepad's A presses it. A chosen button shows `over`.
- Screen readers hear `says` on the instance, else the setting called `label`, else the instance's name.

## The rest of "strobe"

```ts
import { keys, pointer, pads, random, save, table, sounds, game, map } from "strobe";
```

- `keys.down("left")` (is held), `keys.hit("space")` and `keys.up("space")` (went down or up in this step), `keys.typed` (the letters of this step). One pressed and let go within a step is a hit and not down. Names are for places on the keyboard, the same on every layout: `a` to `z`, `0` to `9`, `left right up down space enter escape shift ctrl alt tab backspace`.
- `pointer.x`, `.y`, `.down`, `.hit`, `.up`, `.here` (over the game): the mouse, or the first finger until it is lifted, in the scene's coordinates. `pointer.on` is the clip that got the press, or `null`. `pointer.wheel` is what was turned in this step, in notches, down above 0. `pointer.all` has the mouse and every finger as `{ id, x, y, down, hit, up }`, in the order they came. The mouse is 0.
- All of it is the state of this step, the same for whoever asks.
- `pads[0]?.down("a")`, `.left.x`, `.right.y`.
- `random()`, `random.whole(1, 6)`, `random.pick(list)`, `random.chance(0.3)`, `random.mix(list)` for a new list. `Math.random` is the same one inside a game. `random.seed` can be read and set; it comes from the clock, and is 1 in tests and `strobe play`.
- `save.set("progress", { level: 3 })`, `save.get("progress", { level: 1 })`, `save.remove("progress")`, `save.names()`. See "Saving".
- `table("items")` reads `data/items.csv`: `table("items").get("sword").price`, `.rows`, `.find(r => r.price < 10)`. Column names and types are known while typing. A name with a folder counts from the project's folder: `table("levels/waves")`. A column has one type: with one word in it, all its cells are text. Empty is `null`. Rows are frozen.
- `data("story")` reads `data/story.json`, frozen too.
- `const music = sounds.music("theme")`, then `music.go("fight")` goes to another part of a song on the next bar (343).
- `sounds.music("theme", { fade: 1 })` plays one piece at a time, `sounds.volume = 0.5`, `sounds.musicVolume = 0.7`, `sounds.stop()`. See "Sounds".
- `game.time` (seconds played, only while it runs), `game.steps`, `game.scene` (its name), `game.say("text")` for the console.
- `game.pause()`, `game.resume()`, `game.paused`. Paused, only an open menu (`"menu": true`) and what is in it moves, reacts and gets `update`. Another scene always starts running. No `Date` for game rules: the test below could not repeat it.
- `map`: see below.

## Sounds

- **A name** is a file in `audio/`, or else in `music/`, without its ending: `"steps/gravel-1"`. Files are `.wav`, `.mp3`, `.ogg` and `.flac`. An unknown one is an error with the nearest name. `{ sound: click }` on a frame or a button is the same as `sound("click")`.
- **What is set beside the file** (`sound-and-tables.md`) holds here too, and code comes on top. `vary` has a row of chance of its own, so a sound more or less changes no `random()`.
- `volume` goes from 0 to 4 and `pan` from -1 to 1, with `"place"` for where the clip is on the stage when it begins. `speed` 2 is twice as fast and an octave higher.
- **A loop ends with its clip.** A short sound plays to its end. Music belongs to no clip and goes on in the next scene.
- `sounds.music("theme", { fade: 1, loop: true, volume, speed })`: the piece that plays now fades out in a second, and the new one begins at once, also when it is the same. `sounds.music(null, { fade: 2 })` only ends it. `sounds.volume` is for everything and `sounds.musicVolume` for the music besides. `sounds.stop()` ends all, with the music.
- **At most 32 at once**, and at most 4 of one file begun within 50 ms: the oldest ends. Music counts, but is never the one to end.
- They begin at the end of the step, in the order in which they were asked for. `playing` is counted in steps from the length of the file and never asks a speaker, so a game goes the same way with sound and without. A sound that was told to stop is not `playing`, though it may still fade.
- Files are read before they are needed: at the start and when a scene opens, those whose names stand as plain text in the code, on its frames and on its buttons. The scene waits for that, at most 3 seconds. A name that code puts together is read when it is first asked for: that one time it is left out, and the console says so.
- `strobe play --json` lists under `sounds` what would be heard: `step`, `path`, `volume`, `pan`, `speed`, `loop`, `music`, and `ended` for one that was ended early.

## Saving

- `save.set` takes any JSON, up to 1 MB for each name and 5 MB together. More is an error, and so are functions, clips and `NaN`, with their place: "progress.hero is a clip." It gives `false`, with one line in the console, when it could not be kept, and the game goes on.
- `save.get` gives a copy, or its second value (else `null`) when there is none. One that cannot be read counts as not there.
- **In the Play tab** each name is a file in `.strobe/play/saves/`, which is not under version control. The one before stays beside it as `.old`, for when the newest is broken. **Forget saved values** in the tab's dots menu, or `strobe saves --forget`, takes them away.
- **In `strobe play` and `strobe test`** every game begins with nothing saved and leaves nothing behind, so each run is the same.
- Whoever runs a game says where it is kept, with `keep`, `kept` and `kept_names` of `Files`.

## The step

The game moves in steps of the same length, 60 a second unless `strobe.yaml` says otherwise (`game.step`) (an imported Flash game keeps its own rate). The picture is drawn once for each screen refresh, showing the last step. After a pause of more than a quarter of a second the lost time is dropped, not caught up.

One step, always in this order:

1. Keys, pointer and gamepads of this step are taken in.
2. Buttons change state. `over`, `out`, `press`, `release` are told.
3. Timelines move on, if a frame is due. Each keeps its own frames a second. Instances appear and go.
4. `start()` of new ones, outer before inner, back to front.
5. Frame calls.
6. Moves over time go on. Then `update(dt)` of all, in the same order. What is added from here on waits for the next step.
7. Sounds begin and end. A change of scene happens: `onRemove` for all, and the new one starts in the next step.
8. What waits for a promise goes on.

**The same input gives the same game.** Steps, random numbers (from a seed) and order are fixed, so a game can be played without a screen and gives the same result every time in the same player. Between two different browsers the last digits of `Math.sin` may differ; do not build a shared contest on it.

## Playing without a screen

`strobe play my-game --script tests/first-level.play.yaml` (565) plays as fast as it can and answers with what happened. For agents, and as one of the three kinds of test that `strobe test` runs (`testing.md`):

```yaml
scene: level-1
steps:
  - hold: [right]
    for: 60
  - press: playButton
  - until: scene == level-2
    most: 600
  - expect: hero.x > 400
  - picture: /tmp/end.png
```

It is read through `yaml.rs`, so a script from the pipe may be JSON as well.

- The steps are `wait`, `hold` with `for`, `press`, `drag` with `for`, `tap`, `type`, `until` with `most`, `expect`, `say`, `picture` and `goto`. The template's skill `game-code` has the table of them. `seed: 7` beside `scene` says where chance begins, and `--seed` wins over it.
- `press` moves the mouse there, holds it down for 2 steps and lets go in the third. `tap` does the same with a key. `goto` takes 2 steps: the scene opens at the end of the first and starts in the second.
- **Comparisons are read, never run.** Names are looked up from the scene on: instances, then their numbers, settings and fields. On the right side a single word is a word, so `hero.part == idle` needs no quotes; `scene.lives` is the scene's own `lives`. `step` and `time` count all steps of the play, paused ones too. An `until` goes on while a name is not there yet, and its failure says so.
- A failed `expect` is noted and the play goes on. Any other failure, and the first error in the code, ends it.
- `--all` plays every `tests/**/*.play.yaml`, several at once, and those of older projects that end in `.play.json`. `--json` gives everything as data. The exit code is 0, 1 for a failure or an error in the code, 2 when it could not start, which also means mistakes that keep the code from loading.
- 60 seconds of real time are the most for one script, or what `--seconds` says.

## Maps

Maps are data; game code asks and moves. The work is done by `strobe-map`.

- `const m = this.scene.ground`: an instance that shows a map (a shape of kind `map`) has these calls. `map("cave")` reads `levels/cave` without showing it.
- Asking: `m.cols`, `m.rows`, `m.name`, `m.data`, `m.tile(col, row, layer?)` gives the tile's name and `m.about(col, row, layer?)` its table row, `m.height(col, row)`, `m.is("walk", col, row)`, `m.find("water")`. Without a layer the top tile counts, on every cell that it covers. Outside of the map: `null` or `false`.
- Its objects with a clip are instances inside it, by their names; `start(data)` gets their data. `m.objects("Door")` by clip, `m.object("gate-1")` by name or id, `m.places("start")` those without a clip.
- Places: `m.toScene(col, row)` gives x and y, `m.toTile(x, y)` the way back, slopes and heights included, and `m.toPlace(x, y)` with fractions. The same calls for square and isometric maps.
- `m.path([1, 2], [6, 0], { corners, near, most, avoid, rule })` gives the cells to walk without the start, or `null`. `m.reach([2, 3], { steps: 5, corners, avoid, rule })` gives an area with `cells`, `has`, `cost` and `way`. It stays in Rust, a picture of that moment; the last 64 of a scene are kept. Without `most` a path looks at the whole map.
- **The game's own rule:** `rule: (to, from) => number | false` for steps, on top of `m.step(to, from)`, and `blocks: (col, row, line) => boolean` for sight, on top of `m.hides(col, row, line)`. Rust calls it through `host.search`, at most once for each step, and nobody holds the world meanwhile: it may ask everything and change nothing on the map.
- `m.sees(from, to, { blocks })`: the straight line between two cells, from eyes 1 step above the ground, the same both ways.
- `m.mark("walk", cells, { color, alpha })` colours cells under all that stands, until `m.mark("walk", null)`, `m.mark(null)` or the end of the scene. `strobe play` lists the marks that are there at the end, with `--json` under `marks`.
- `hero.walk(m, path, { speed: 3 })` moves tile by tile, sorts it in front of and behind things, and tells `step` in the middle of each tile and `arrive`. Its promise is like that of `to`. `halt()` ends it on the next tile, `halt(true)` now. It moves in point 3 of the step.
- `m.stand(hero, col, row)` puts a clip of the scene on a tile, `m.add("Coin", { col, row })` a new one, `m.leave(hero)` takes it off. While it stands there it has `col`, `row`, `high`, `facing` and `walking`; `x` and `y` follow and cannot be set. It is inside the map then, and who held it before still finds it by its name.
- `m.change(col, row, "rubble")` changes a tile while the game runs: a wall that falls. It is not saved.
- Players making maps of their own is not planned.

## Errors

A broken line stops the game in the editor and shows: `library/Ball.ts:12 speeed is not defined`, with **Open** and **Go on**. In a published game the error goes to the console and that one call is skipped, so one bad button does not end the game. A loop that never ends is stopped after 2 seconds in the editor and in tests.

Changing a file while the game plays puts the new code into the running clips: values and places stay, methods are new. When that is not possible, the scene starts again.

## How TypeScript becomes what runs

- **Types are taken out, nothing else changes.** `swc_ts_fast_strip` (Apache-2.0, 62.0) replaces types by spaces, so line and column of an error are those of the file. No source maps, no bundler, no Node. Tried: 0.2 ms for a small file. The few TypeScript words that make code (`enum`, `namespace`, `constructor(private x)`) are errors with a hint.
- **Checking** is done by TypeScript's own compiler, version 7, which is one program without Node. nsh uses the same one. Strobe downloads it once (10 MB) and keeps it. It also answers for completion in the code page, over the language server protocol.
- **In the browser** the game's files run as they are, as modules.
- **In programs and in the editor** they run in QuickJS, a small JavaScript engine:

| Engine | Licence | Size | Speed | |
|---|---|---|---|---|
| QuickJS-ng through `rquickjs` | MIT | 1.7 MB (measured) | 1,000 clips with a small `update` each: 2.3 ms a step (measured) | Chosen |
| Boa 0.22, all in Rust | MIT | 8.3 MB (measured) | the same: 7.1 ms a step (measured) | The way out if C code becomes a problem |
| V8 through `deno_core` | MIT | 30 MB and more | fastest | Too large for a small game |

The window is made with nsh, which already carries a build of QuickJS called `quickjs-jit`. Two builds in one program would clash, since both have the same C names. So Strobe uses the same package and version as nsh, everywhere, and the version changes together with nsh's.

Both run the same small library, `crates/strobe-game/js/strobe.js`, over the same few calls into Rust. The state of the game (places, frames, settings) lives in Rust; JavaScript holds only the user's own values.

## Material from an old Flash game

The aim is a **remaster or a remix**, made by an agent from what the old game leaves behind. Not a copy that runs the same.

1. **The library comes first.** The `.swf` gives every drawing, part, movement, effect, picture and sound. An older `.fla` gives the maker's own layers, keys, tweens, names and scripts. The `.swf` has a place for every frame, and these frames decide for each clip whether the keys are right; where they are not, or there is no `.fla`, the import works few keys out of the frames. Every part stays one clip. What gets no proven name this way stands in a list that the maker or an agent fills in before the import runs again. A clip whose frames were a choice, such as what a hand holds, becomes one clip with a setting of named choices, shared by all movements, so a change shows everywhere. A strong glow around text becomes an outline; other filters are only noted. A `.fla` of Flash CS5 or later is a zip of readable XML with real names and tweens; it is read too, but that comes last (580, 582).
2. **Scripts are for reading.** They lie in `references/flash/scripts/`, sorted like the library, with a guide to who does what and a table of all named numbers. A class that exists only compiled is listed with its names, its methods and what they use. We decompile no further, translate nothing and run nothing. The maker may put a decompiler's output beside the listing.
3. **Levels become map files** by a short recipe, whether they were XML in a class, nested arrays in a function, or text. Lists of numbers, such as guns, become tables with column names in `data/`.
4. **A skill, `remaster`,** leads the agent: learn the old game, agree on the new one with the person, put the material in order, build one piece that can be played, then more.

## Left out

Physics with weight and springs (a game may write its own), playing over a network, 3D, running ActionScript, code from outside packages, typing into a text field on the stage.
