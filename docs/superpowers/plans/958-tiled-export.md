# Tiled export and round trips
<!-- dangle: depends=957 -->

This is part 4 of the old plan 955. Import is 955–957. Do not rewrite it here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/command-line.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-core/src/tiled/read.rs`, `import.rs`, `crates/strobe-cli/src/tools.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Take a Strobe map back out as a `.tmx` so a person can open it in Tiled, and import it again with nothing lost.

## Files

- new `crates/strobe-core/src/tiled/export.rs`
- `crates/strobe-core/src/tiled/read.rs` / `import.rs` — read the `strobe_heights` property back
- `crates/strobe-cli/src/tools.rs` (and `main.rs` if needed)
- `crates/strobe-core/tests/tiled.rs` — export/round-trip tests
- `docs/design/command-line.md` / `settings.md` entries if needed

## The command

```sh
strobe map export levels/hill.map.yaml --to hill.tmx
```

- Rows as CSV layers.
- The tile set as `.tsx` with a picture for each tile (clips drawn at frame 1).
- Objects, paths, groups, picture layers, kinds as classes, `data` as properties.
- Tiled has no heights and slopes: write heights as a layer property `strobe_heights` with the rows as text, and make the import read it back. The report says so.
- Add the command to the tools list (067) so MCP has it too. Help has an example that runs; mistakes say what to do next.

## Tests

In `crates/strobe-core/tests/tiled.rs`:

1. Out and in again: the same map, with heights, for the example map.
2. Out and in again for 100 random maps: same cells, heights, layers, objects and kinds (except what Tiled cannot say, which is reported).
3. The `.tmx` and `.tsx` parse as valid XML and contain names, CSV rows, classes and properties.
4. A report is printed for what Tiled cannot carry; heights read back through `strobe_heights`.
5. By hand, if Tiled is installed: open an exported map in it behind `bin/hidden`. If it is not installed, say so in the report; do not claim to have tested it.

## Left out

Hexagonal and staggered maps, worlds, terrain sets, other editors' formats, importing changes from Tiled after export (re-import handles it).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test tiled`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
