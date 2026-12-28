# Objects on a map, with settings

<!-- dangle: depends=930 -->

Carries out "objects with their settings" of `docs/design/maps.md`.

**Goal:** put a hero, coins, doors and gates on a map, fill in their settings, and connect one to another, so that game code finds them.

**What is there already:** places without a clip, `kind`, `covers` and links are in the format since 910; stand-ins from `levels/kinds.yaml` since 922. Read "The format" below as what this plan has to keep working. **What may not be there:** the fields for settings of 120 (look in `done/`). Without them, make them here as a component of their own, `src/fields.tsx`, for all types of 060, so that 120 takes it over. Clips are dropped from Files when there is no Library.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `docs/design/library.md` (settings), plan `060`'s code (`settings.rs`) and `120`'s (fields for settings in Properties), `crates/strobe-map/src/edit.rs`, `src/map.tsx`.

## Files

`crates/strobe-core/src/maps.rs`; `ext/strobe-native/src/map.rs`; `src/map.tsx`, `src/map.ts`; `crates/strobe-map/src/format.rs` (areas and links); `crates/strobe-core/src/check.rs`; `Map.test.tsx`; the template's `maps` skill.

## The format

```yaml
objects:
  gate-1: {name: gate, clip: library/Gate.clip.yaml, at: [6, 1], set: {color: "#8b5a2b"}}
  lever-1: {clip: library/Lever.clip.yaml, at: [2, 4], data: {opens: "@gate-1", delay: 0.5}}
  area-1: {name: trap, at: [3, 3], covers: [2, 1], data: {damage: 10}}
```

- An object without `clip` is an **area**: `covers` is its columns and rows, its `at` the middle of its first cell. Nothing is drawn in the game.
- A text in `data` that begins with `@` and an id is a **link** to another object. Text that should begin with `@` is written `@@`.
- `covers` on an object with a clip says how much ground it takes, for what is in front (plan 920 used the clip's `data.covers` or 0.6; this one wins).
- Two objects may have the same `name`; ids are unique.

## The Object tool (O)

- A press on an object selects it; Shift adds; a drag on empty ground makes a box. The Library's clips can be dropped on the map; with the tool in hand, a press on empty ground puts another of the last one.
- A drag moves. Places snap to the middle of cells; with Alt, to nothing; with Shift, to halves. An object stands on the ground of its cell by itself; its `high` is only what is added.
- Arrow keys move by one cell: up is a smaller row in both views. Ctrl+D doubles. Delete removes.
- `A` then a drag makes an area. Areas show as a thin violet outline on the ground with their name. A place of one cell is made by a press without a drag, and looks as 922 shows it.
- Links show as thin curved lines with a small arrow, for the selected object only, both ways.

Properties for one object: **Name**; **Place** (column, row, height); **Settings** of its clip, with the same fields as an instance on the stage (use that component, do not write another); **For the game**: the rows of `data`, each a name and a value, and Add. The kind of value follows from what is typed: yes and no, number, text, or a link. For a link there is a small target button: press it, then press the object on the map. For several objects: only what they share, and a change goes to all.

The panel `Tiles` gets a second page, **Objects**: a list with picture, name and place, and a search. A press selects and brings it into view. This finds things on large maps.

## Checks

`strobe check` says: a link to an object that is not there; an unknown setting, or one of the wrong type; a clip that is missing; an object outside the map; an object whose cell has `walk` no, as a note.

Removing an object that others link to asks nothing: the links stay, and Properties shows them in red with "gate-1 is gone". Undo brings it back.

## For game code

The names in game code are settled by the plans of the 500s; look there first. What this plan makes sure of in `strobe-map`: `map.object(id)`, `map.named(name)` and `map.of_kind(kind)` (all of them), `map.at(col, row)` (objects and areas over a cell), and that `data` keeps its order.

## Tests

1. Round trips of the three lines above; `@@`; a link to nothing is a finding, not a failure to load.
2. Moving, doubling (new id, same settings; links between two doubled objects go to the doubles), removing, each with undo.
3. Pointer on an object that stands behind a house: the house covers it, so a press takes the house's tile only with the Pick tool; the Object tool takes the object.
4. Put a clip with settings on the map in `Map.test.tsx`, change its color in Properties, see it in the picture, and find it in the file. Run it with `bin/hidden`.
5. The largest case: 5,000 objects; selecting and dragging stays under 8 ms for each move in a release build.

## Left out

Paths (944), typed settings and templates (942), objects that are drawn by code.
