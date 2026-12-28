# The guides and the example with YAML scenes
<!-- dangle: depends=057 -->

Read first: `AGENTS.md`, `docs/design/settings.md` ("Scenes, clips and boards"), `crates/strobe-core/template/.agents/skills/scenes/SKILL.md`, `crates/strobe-core/tests/examples.rs`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Whoever reads Strobe's guides writes YAML scenes, and every example in them is read by a test.

Files: the template's `AGENTS.md` and skills `scenes`, `game-code`, `project-layout`, `check-your-work`; `examples/first-bounce` (by `strobe to-yaml`, and the copies of the guides); `crates/strobe-core/tests/examples.rs`; `bin/test`, `bin/strobe`; `README.md`; this repository's `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `write-plan/SKILL.md`.

## What to do

- **`scenes`:** every example in the form of 057. "JSON has no comments" goes. New, short: colours always in quotes, because `#` begins a comment; an empty key is `shapes: []`; two spaces for each level, no tabs; old `.json` scenes work, and `strobe to-yaml` changes a project over.
- **Two gaps two small agents found when they wrote scenes from this guide:** it does not say what a path's `w` and `h` do to its `points`, nor whether `points` move in a tween. Look in `tween.rs` and `format.rs`, try it with a picture, and write down what is true. Both also stumbled over writing the same group in every key: say "Give a thing that moves often a clip or a layer of its own, so that a key has little to repeat".
- `examples.rs` reads the `yaml` blocks where it read the `json` ones.
- `bin/test` looks for `"at": 21` in a saved scene: change it to the new form.
- The example project is changed over by the command and looks the same: compare pictures of frames 1, 13 and 30 before and after.
- Elsewhere in the repository, `git grep -nE "\.(scene|clip)\.json"` finds only tests of the old form, `done/`, and places that speak of old files on purpose. List them in your answer.

## Tests

- `examples.rs`, and a project made anew: `strobe check` prints nothing.
- **A look from outside:** take the finished `scenes` guide alone and write from it, by hand, a scene with a group, a tween and a clip with a button. `strobe check` prints nothing at the first try, or the guide is mended.

## Left out

Anything in the engine. Other projects.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test examples`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
