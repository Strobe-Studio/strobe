# Rule cards: When, If, Then

<!-- dangle: depends=880 -->

> **Find out first:** does the list of words below cover a real level? Take the first of the isometric games, write its rules as cards on paper, and count how many need `call`. If more than a third do, add the words that are missing, or report that cards are not worth it, before you build the page.

Carries out "Rule cards" of `docs/design/directed-animation.md`. Needs the game code of the 500s (`on`, `touches`, `update`, methods, settings) and Play in the editor.

**Goal:** a person or an agent writes simple rules without code, changes their numbers while the game runs, and tries one by itself.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/game-code.md`, the code that finds `library/<Name>.ts` for a clip.

## Files

`crates/strobe-core/src/rules.rs` (format, checking, TypeScript), `project.rs` and `check.rs`, `src/rules.tsx`, `src/pages.tsx`, `crates/strobe-core/tests/rules.rs`, `Rules.test.tsx`, the template: a skill `rules`.

## The format

As in the design note: `logic/hero.rules.json` with `strobe`, `for` (a clip, a scene, or `game`) and `rules`, each with `id`, `name`, `when`, `if`, `then`, and `off: true` when switched off.

| `when` | |
|---|---|
| `{"touches":"Coin"}`, `{"leaves":"Coin"}` | begins or ends touching an instance of that clip |
| `{"press":true}` | is pressed |
| `{"key":"space"}`, `{"key":"space","held":true}` | |
| `{"every":2.5}`, `{"after":3}` | seconds |
| `{"starts":true}` | appears |
| `{"frame":"land"}` | its timeline comes to that label |
| `{"becomes":"lives","is":"<=","than":0}` | once, when it turns true |
| `{"tile":"water"}` | steps on a tile of that name; `{"tile":"walk","is":false}` asks a column of the tile set |

| `if` (all must be true) | |
|---|---|
| `{"value":"coins","is":">=","than":10}` | `is`: `= != < <= > >=` |
| `{"value":"alive","is":true}` | |
| `{"near":"Door","within":80}` | |
| `{"chance":0.3}` | |

| `then` (in order) | |
|---|---|
| `{"set":"alive","to":false}`, `{"add":1,"to":"coins"}` | |
| `{"move":[4,0]}`, `{"push":[0,-12]}`, `{"put":[100,200]}` | `push` sets the clip's own `vx`, `vy` if it has them |
| `{"play":"run"}`, `{"goto":"level-2"}`, `{"restart":true}` | |
| `{"make":"Spark","at":"self"}`, `{"remove":"self"}` | `self` or `other` |
| `{"sound":"coin"}`, `{"say":"Well done"}` | `say` sets the scene's setting `message` |
| `{"wait":0.5}` | the ones after it come later |
| `{"call":"bounce"}` | a method of the clip |

Values are settings of the clip or, with `scene.` or `game.` in front, of the scene or the whole game. A number may be `{"value":3,"min":0,"max":10}`: that is a slider.

## To TypeScript

`pub fn to_typescript(rules: &Rules) -> String` writes `logic/hero.rules.ts`. The first line: `// Made from hero.rules.json. Change that file, not this one.` One function for each rule, named after it, with the card's sentence above it:

```ts
import { random, type Clip } from "strobe";
export const numbers = { "rule-1.then.0": 1 };

export function rules(self: Clip): void {
  // Coins: when it touches a Coin, if alive, add 1 to coins, remove the coin, play coin.
  self.on("touch:Coin", (other) => { … });
}
```

- The clip's class need not know: the game's start attaches the rules of a clip to each instance after `start()`. Use the way the 500s attach a clip's own file. If `on` has no `touch` yet, write the check into one `update` in the generated file, not into the engine.
- The file is written when the JSON is saved, and by `strobe check --fix` and before Play and Publish. The JSON decides: an old `.ts` is written again.
- The generated file passes the project's own type check. An unknown clip, label, sound or method is found by `strobe check` with the rule's name: "Coins plays the sound coin, but there is no audio/coin."

## The page

`.rules.json` opens as a page 720 wide. Each card is one row that reads as a sentence, with the words that can change as pressable parts: **When** it touches *Coin* **if** *alive* **then** add *1* to *coins*, remove *the other*, play *coin*. A press on a part opens the menu for its kind: clips, labels, sounds, settings and tiles come from the project. A plus at the end of each part adds one more; drag the handle to change the order; a switch turns the card off. **New rule** at the end. **Show the code** opens the `.ts` beside it, to read.

Numbers are fields that can be dragged. **While the game plays in another tab, a change of a number arrives in it at once** (through `numbers`), without a new start; any other change does what a change of code does.

**Try it** on a card plays an empty room of 1280 by 720 with a floor: one instance of the clip in the middle, one of the clip named in `when` beside it, only this rule on. The room is made in memory and not saved.

## Tests

1. Each word of the three tables: JSON to TypeScript compared with a written text, and the result passes the type check.
2. Played without a screen: the coin rule adds once and not at every step of the touch.
3. `wait` in the middle; a clip removed while it waits: nothing more happens and there is no error.
4. A number changed during play counts from the next step.
5. The page: make the coin rule with the mouse only, save, play, see the number go up. Pictures at both sizes. Use `scripts/hidden.sh`.

## Left out

Rules inside rules, either-or (use two cards), drawing lines between boxes, turning code back into cards.

Done when: `scripts/test.sh`
