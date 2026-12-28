# Kinds of objects: settings with types, and templates
<!-- dangle: depends=940 -->

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/library.md` (settings), `docs/design/settings.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-core/src/maps.rs`, `src/map.tsx`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A game says once what a start place, a door or a guard is: how it looks in the editor, which settings it has, of which type, and what they are at first. Then everyone puts such things on maps and fills in fields. It is what other tile editors have as classes, templates and custom types, in one file.

Files: new `crates/strobe-core/src/kinds.rs`; `maps.rs`, `check.rs`, `project.rs`, `live.rs`; `ext/strobe-native/src/map.rs`; `src/map.tsx`; `crates/strobe-cli/src/tools.rs`; the template's `maps` skill; `docs/design/maps.md`.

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

**A map keeps only what differs.** `{kind: guard, at: [4, 2], data: {gun: m14}}`. So a change to the kind changes every guard on every map. What an object says itself always wins.

`kinds.rs` has one function that everybody uses: `full(object, kinds) -> Object`, with everything filled in, and `Project::full_map(path)` gives a whole map that way, without stand-ins. What draws or plays a map outside the editor takes it from there: `strobe render`, the painter of scenes, and the running game: 570 came before this and has one function that hands a map to the game, which now uses `full_map`. So `strobe-map` and game code know nothing of kinds except the word `kind`.

## In the window

- The panel's page **Objects** (940) begins with the kinds, each with its picture and `says`. A press takes one in hand; a press on the map puts it down.
- Properties of an object show a field for each entry of `data`, by its type: a switch, a number with its limits, a list to choose from, a colour, the target button for a link. A value that differs from the kind has a dot; a press on the dot puts it back. Values the kind does not have stay below, as in 940, and are kept.
- **Make a kind of this** in the object's menu: asks for a name, writes the object's look and data into `kinds.yaml`, and the object then keeps only its place.
- **Open the kinds** opens the file as text. A page to edit kinds is left out: the file is short.

## Checks and commands

`strobe check`: an unknown kind, with the nearest name; a value of the wrong type or outside its limits, with file and line; a link to an object of another kind; a row that the table does not have. An object with no kind is fine.

`strobe map kinds [--json]` lists them with their fields. `strobe map objects <map> [--kind start]` lists objects, filled in.

## Tests

1. Each type: read, wrong value, limits; `like` over two steps; a circle; an object that changes one value; putting a value back removes it from the file.
2. `full_map` and its packed form: everything filled in, and no `stand_in`. The same in a running game: an object whose clip and data come from its kind.
3. A file from 922 with only `stand_in` and `color` still works. No `kinds.yaml`: everything as before.
4. Changing `kinds.yaml` while a map is open changes the map's page and its fields within a second.
5. `Map.test.tsx`: put down two starts, change `side` of one, undo; make a kind of an object; read the files. Screenshots of the page and of Properties. Look at them.

## Left out

A page to edit kinds, kinds with their own code, types for tiles (their columns are the tile set's).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core kinds` and `bin/hidden nsh test --target linux Map.test.tsx`.
- Every test above exists and passes, and you have looked at the pictures.
- Say plainly what you did not test. Do nothing from "Left out".
