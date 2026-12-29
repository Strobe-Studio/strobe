---
name: game-code
description: Use when writing or changing the code of a game in a Strobe project - what clips and scenes do, keys, pointer, chance, tables, rules - and to play it by a script with strobe play and check what happens.
---

# Game code

TypeScript, one file beside each clip or scene that needs one: `library/Hero.ts` beside `library/Hero.clip.yaml`, `scenes/level-1.ts` beside `scenes/level-1.scene.yaml`. Code of no clip goes in `logic/`. A clip without a file still plays. There are no packages.

`library/Hero.ts`:

```ts
import { Clip, keys } from "strobe";

export default class Hero extends Clip<"Hero"> {
  speed = 240;                                  // values of your own

  start() { this.play("idle"); }                // once, when it appears
  update(dt: number) {                          // every step, 60 a second
    if (keys.down("right")) this.x += this.speed * dt;
    if (keys.down("left")) this.x -= this.speed * dt;
  }
  async cheer() {
    await this.to({ y: this.y - 60 }, 0.2);
    await this.to({ y: this.y + 60 }, 0.2, { ease: "in" });
  }
}
```

`logic/rules.ts`:

```ts
export function near(a: { x: number; y: number }, b: { x: number; y: number }, reach = 60) {
  return Math.hypot(a.x - b.x, a.y - b.y) < reach;
}
```

`scenes/level-1.ts`:

```ts
import { Scene } from "strobe";
import { near } from "../logic/rules";

export default class Level1 extends Scene<"level-1"> {
  coins = 0;
  lives = 3;

  start(data?: { lives: number }) {             // what goto gave it
    this.lives = data?.lives ?? 3;
    for (const x of [400, 600]) this.add("Coin", { x, y: 360 });
    this.homeButton.on("press", () => this.goto("home"));
  }
  update() {
    for (const coin of this.all("Coin")) {
      if (!near(this.hero, coin)) continue;
      coin.remove();
      this.coins += 1;
      this.hero.cheer();
    }
    if (this.coins === 2) this.goto("level-2", { lives: this.lives });
  }
}
```

`this.hero` is the instance with `name: hero` in the scene file.

## A clip

| | |
|---|---|
| Place and look | `x` `y` (its pivot, the middle if none is set), `w` `h` `scale` `turn` (degrees) `alpha` (0 to 1) `visible` `depth` (small is behind, `null` for none) `off` (a button that does not react) |
| Timeline | `play()`, `play("run")` round and round, `play("hit", { once: true, then: "idle" })`, `stop()`, `goto("run")` and `goto(12)` stand still there; `frame` `part` `playing` |
| Family | `scene` `parent` `name`, each named instance inside, `all("Coin")`; a setting by its name: `button.label = "Go"` |
| New ones | `add("Coin", { x, y, name, depth, pivot, set: { color: "#ff0000" } })` gives it back, `remove()`, `toFront()`, `toBack()` |
| Over time | `await this.to({ x: 400, alpha: 0 }, 0.5, { ease, wait, short })`, `from`, `wait(1)`, `ended()`, `next("press")`, `halt()`. Ease: `linear in out in-out`, also `in-back`, `out-bounce` and so on |
| Events | Methods `onPress({ x, y })` `onRelease` `onOver` `onOut` `onEnd` `onRemove`; `on("press", fn)` gives back what ends it; `tell("hit", 3)` calls `onHit(3)` and those who listen |
| Points | `toScene(x, y)`, `fromScene(x, y)` give `{ x, y }` |

A scene is a clip with `goto("level-2", { lives: 3 })` for another scene, `data` and `restart()`. It cannot be moved itself.

- `keys.down("left")` is held, `keys.hit("space")` and `keys.up("space")` in this step, `keys.typed`. Names: `a` to `z`, `0` to `9`, `left right up down space enter escape shift ctrl alt tab backspace`.
- `pointer.x` `.y` `.down` `.hit` `.up` `.here` `.on` (the clip it went down on) `.wheel` `.all` (the mouse and all fingers).
- `game.time` `game.steps` `game.scene` `game.pause()` `game.resume()` `game.paused` `game.say("text")`. Paused, only an open menu goes on.
- `random()` from 0 up to 1, `random.whole(1, 6)`, `random.pick(list)`, `random.chance(0.3)`, `random.mix(list)` gives a new list. `Math.random` is the same one.
- `table("guns")` reads `data/guns.csv`, whose first line has the names: `.get("rifle").price` by the first column (`undefined` when it is not there), `.find((r) => r.price < 10)`, `.filter`, `.rows`, `.length`, `for (const r of table("guns"))`. `table("levels/waves")` is one elsewhere. Cells are numbers, `true` or `false`, or text, empty ones `null`; one word in a column makes all of it text. Formulas are not worked out yet. `data("story")` gives what is in `data/story.json`. Neither can be changed: copy a row with `{ ...row }`.
- `this.sound("bounce", { volume: 0.8, pan: -0.3, speed: 1.2, loop: true })` plays `audio/bounce.wav`, or else the file in `music/`; one in a folder is `"steps/gravel-1"`. `pan: "place"` is where the clip is. It gives the sound back: `.stop(0.2)` fades it out, `.volume = 0.5`, `.to({ volume: 0 }, 1)`, `.playing`. A loop ends with its clip.
- `sounds.music("theme", { fade: 1, loop: true })` plays one piece at a time and goes on in the next scene; the one before fades out. `sounds.music(null, { fade: 2 })` ends it. `sounds.volume`, `sounds.musicVolume`, `sounds.stop()`. Write the names of sounds as plain text, not put together, so that they are read before they are needed.
- `save.set("progress", { level: 3 })` stays for the next time the game starts: see Saving below. `save.get("progress", { level: 1 })`, `save.remove("progress")`, `save.names()`.
- **On a map, count in columns and rows:** `hero.col`, `m.tile(col, row)`, `hero.walk(m, way)`. See `.agents/skills/maps/SKILL.md`.
- **Not there yet:** gamepads, touching and walls. Compare places instead.

**Without code:** `press: {goto: level-1}` on an instance, `- {at: 13, call: land}` under `calls:` in a scene or clip file. `call` runs the method of that name. See Buttons and actions in `.agents/skills/clips/SKILL.md`.

## Saving

An older version of the game may have saved something else, so look at what is in it.

`logic/progress.ts`:

```ts
import { save } from "strobe";

export function load() {
  const p = save.get("progress");
  return { level: Number.isInteger(p?.level) ? p.level : 1, coins: Number.isFinite(p?.coins) ? p.coins : 0 };
}

export function keep(level: number, coins: number) {
  return save.set("progress", { level, coins });
}
```

Save when something is reached, not in every step. It takes text, numbers, lists and objects, up to 1 MB for a name, but no clips: save their `x` and `y`. `strobe play` and `strobe test` begin with nothing saved. What the Play tab has kept: `strobe saves`, and `strobe saves --forget` to begin anew.

## Rules

- No `Date`, no `setTimeout`: a paused game would go on. Use `game.time`, `update` and `await this.wait(1)`.
- Multiply what moves in `update` by `dt`.
- Once code has set a number such as `x`, the timeline does not move it any more.
- Two files must not import each other. Put what both need in a third.
- Values that outlive a scene are plain variables in a file in `logic/`. Rules and sums go there too, without clips.
- A field may not have the name of something every clip has. Set `this.x` in `start()`.
- Prices, speeds and other numbers to balance go in a table in `data/`, not in the code.
- Chance is another one in every game, but the same in every `strobe play`. `seed: 7` beside `scene` in a script, or `--seed 7`, gives another one.

## Check it

After changing code: `strobe test`. It checks the project, runs the rule tests and plays every script in `tests/`. A new rule gets a rule test and a new level a play script, short, that would fail without it. What to test and how: `.agents/skills/game-testing/SKILL.md`.

`tests/level-1.play.yaml`:

```yaml
scene: level-1
data: {lives: 2}
steps:
  - hold: [right]
    for: 60
  - expect: count(Coin) == 1
  - say: hero.x
  - hold: [right]
    for: 60
  - until: scene == level-2
    most: 10
```

`for` and `most` stand below the first word of their step, not below its dash. A number as a text or a key needs quotes: `tap: "1"`.

| Step | |
|---|---|
| `wait: 30` | 30 steps with nothing held. 60 are a second. |
| `hold: [right]`, `for: 60` | Keys that are held for so many steps. |
| `tap: space`, `type: Ada` | A key pressed and let go; letters, one in a step. |
| `press: playButton` | An instance, `dialog.okButton` for one inside, or a place: `[640, 360]`. It fails when something is in front of it or it is off. |
| `drag: [[100, 100], [400, 100]]`, `for: 20` | The pointer goes down, moves and lets go. |
| `until: scene == level-2`, `most: 600` | Plays on, with nothing held, until it is true. It fails after `most` steps. |
| `expect: hero.x > 400` | Has to be true now. |
| `say: hero.x` | Puts the value into the answer. |
| `picture: /tmp/end.png` | Draws what is seen now. Look at it. |
| `goto: level-3` | Opens a scene. |

A comparison is a value, one of `== != < <= > >=`, and a value: a number, `true`, `"words in quotes"`, `scene`, `time` (seconds), `step`, `count(Coin)`, or names from the scene on: `hero.x`, `hero.speed`, `dialog.title.label`. On the right a single word is just a word; for a value of the scene write `scene.lives` there.

```sh
strobe play --script tests/level-1.play.yaml                      # or --script - to try one from the pipe
strobe play --all                                                 # every script in tests/
strobe play --scene level-1 --steps 90 --hold right --picture /tmp/a.png   # without a script
```

The answer names the line of the step that failed and what the value was, the errors in the code, and the console. The exit code is 0 when all went well. The same script gives the same result every time. With `--json`, `sounds` lists what would be heard, with the step in which each began. It does not tell whether the game is fun, or how it sounds: say that nobody has played it when nobody has.
