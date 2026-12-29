# Kinds: file, typed values and full objects
<!-- dangle: depends=941 -->

Carries out kinds of objects in `docs/design/maps.md`, engine side.

This is part 1 of the old plan 942. Checks and map commands are 943; window UI is 945. Do not write them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/library.md` (settings), `docs/design/settings.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-core/src/maps.rs`, `crates/strobe-core/src/live.rs`, `crates/strobe-core/src/project.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

One `levels/kinds.yaml` says once what a start place, door or guard is: how it looks in the editor, its typed settings and defaults. Every map object of that kind inherits them, and everything outside the editor uses the filled-in map.

## Files

- new `crates/strobe-core/src/kinds.rs`
- `crates/strobe-core/src/maps.rs`, `project.rs`, `live.rs`
- `crates/strobe-game/src/maps.rs` and wherever maps are loaded for rendering, so they use `full_map`
- new `crates/strobe-core/tests/kinds.rs`

## The file

`levels/kinds.yaml`, one for the project:

```yaml
strobe: 1
kinds:
  start:
    says: Where a soldier begins
    stand_in: {clip: library/Soldier.clip.yaml, set: {look: up-right}}
    color: "#3b82f6"
    data:
      side: {type: choice, options: [player, enemy], value: player}
      order: {type: number, value: 1, from: 1, to: 10}
  guard:
    clip: library/Soldier.clip.yaml
    set: {clothes: enemy-1}
    covers: [1, 1]
    data:
      way: {type: link, to: path}
      gun: {type: row, table: data/guns.csv}
      asleep: {type: yes_no, value: no}
```

- `type`: `text`, `number` (`from`, `to`, `step`), `yes_no`, `choice` (`options`), `color`, `file` (`in`: a folder), `row` (`table`: the first column of a CSV is the choice), `link` (`to`: a kind, may be left out), `list` (`of`: any of the others but a list). Where a clip's settings (060) have the same type, use the same name and the same code to read it.
- `clip`, `set`, `covers` are what an object of this kind has unless it says otherwise. `clip` is seen in the game; `stand_in` only in the editor. A kind may have one of the two, not both.
- `like: guard` takes everything from another kind and changes some of it. A circle is an error that names the kinds in it.
- **A map keeps only what differs.** `{kind: guard, at: [4, 2], data: {gun: m14}}`. A change to the kind changes every guard on every map. What an object says itself always wins.

## One function everybody uses

`kinds.rs` has one function that everybody uses: `full(object, kinds) -> Object`, with everything filled in. `Project::full_map(path)` gives a whole map that way, without stand-ins. Everything that draws or plays a map outside the editor takes it from there: `strobe render`, the painter of scenes, and the running game (570 has one function that hands a map to the game; make it use `full_map`). So `strobe-map` and game code know nothing of kinds except the word `kind`.

`live.rs` watches `levels/kinds.yaml`: when it changes, open maps refresh (the window reaction is tested in 945).

## Tests

In `crates/strobe-core/tests/kinds.rs`:

1. Each type: read a good value, reject a wrong value, enforce limits; `like` over two steps; a circle error names the kinds in it; an object that changes one value; putting a value back removes it from the file.
2. `full_map` and its packed form: everything filled in, and no `stand_in`. In a running game: an object whose clip and data come from its kind.
3. A map from 922 with only `stand_in` and `color` still works. No `kinds.yaml`: everything as before.
4. Changing `kinds.yaml` on disk changes what `full_map` returns (the live notification).

## Left out

`strobe check` findings and `strobe map kinds/objects` commands (943), window UI (945), a page to edit kinds, kinds with their own code, types for tiles.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core kinds`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
