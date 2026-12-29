# Tiled import: command, report, window drop and hostile files
<!-- dangle: depends=956 -->

This is part 3 of the old plan 955. Tile data reading is 955; objects/layers are 956; export is 958. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/command-line.md`, `docs/design/settings.md` ("Adding a setting or a command"), `.agents/skills/verify/SKILL.md`, `crates/strobe-core/src/tiled/`, `crates/strobe-cli/src/tools.rs`, `crates/strobe-cli/src/main.rs`, `src/commands.ts`, `README.md`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Let a person or agent import a `.tmx`/`.tmj` into the project, with a report of what came over and what did not, and make the reader safe against hostile files.

## Files

- `crates/strobe-core/src/tiled/import.rs` / `mod.rs` — top-level import and report
- `crates/strobe-cli/src/tools.rs` and `src/main.rs` — `strobe map import`
- `src/commands.ts`, and the Files drop/File, Import path (`src/files.tsx` or `src/map.tsx` where files are handled)
- `crates/strobe-core/tests/tiled.rs` — extend with hostile-file tests
- `README.md` — mention the import if commands are listed there

## The command and window

```sh
strobe map import town.tmx [--to levels/] [--try]
```

Also accepts `.tmj`. In the window: File, Import, and dropping the file on Files.

- **It ends with a report** of what came over and what did not: "3 layers, 212 tiles, 41 objects. Left out: 2 terrain sets, the font of 3 texts." Nothing is left out silently.
- A second import of the same file asks before it writes over a map that was changed since the last import.
- Add the command to the one list of tools (067) so MCP has it too. Its help has an example that runs; mistakes say what to do next. Document any new entry required by `docs/design/settings.md` or `command-line.md`.

## Broken and hostile files

A `.tmx` comes from strangers:

- at most 64 MB;
- at most 1024 by 1024 cells after cutting;
- unpacked data at most what the size allows — stop unpacking there;
- pictures only inside the file's own folder or below the folder the person names;
- no address on the network;
- no XML entities;
- never a panic.

## Tests

1. Importing each test file through the command and through the top-level function gives the expected map; the report names what was left out.
2. A second import over a changed output asks before overwriting; `--try` writes nothing.
3. Broken files: cut files, a size that lies, a zlib bomb, `../` in a picture's path, 10,000 random changes. Every answer comes in under a second and never panics.
4. Window: dropping a `.tmx` on Files (or File, Import) adds the map to the project; errors show the message.
5. Help output includes an example that runs; the MCP tool list stays in sync.

## Left out

Export (958), Wang sets and terrain, hexagonal and staggered maps, worlds, other editors' formats.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test tiled`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
