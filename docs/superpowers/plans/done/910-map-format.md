# The map file and the strobe-map crate

<!-- dangle: depends=564,062 -->

Carries out "Maps" and "Where the code lives" of `docs/design/maps.md`: the file, the tile set, and the sums between tiles and the screen. Nothing is drawn or edited yet.

**Goal:** a new crate, `strobe-map`, that reads, checks and writes maps and tile sets, and says where a tile is on the screen and which tile a point is on, for square and isometric views.

Read first: `AGENTS.md`, `docs/design/maps.md`, `.agents/skills/verify/SKILL.md`, `.agents/skills/scene-format/SKILL.md` (its rules hold for this format too), `docs/design/settings.md` and `crates/strobe-core/src/yaml.rs` (062).

## Files

| File | What |
|---|---|
| `crates/strobe-map/Cargo.toml`, `LICENSE` | Apache-2.0 (copy the licence of `strobe-player`). Depends on `serde`, `serde_json` and `strobe-table` (545) only |
| `crates/strobe-map/src/lib.rs` | |
| `crates/strobe-map/src/format.rs` | `Map`, reading, checking, writing |
| `crates/strobe-map/src/tiles.rs` | `TileSet`, `Tile` |
| `crates/strobe-map/src/view.rs` | tiles to screen and back |
| `crates/strobe-core/src/maps.rs` (new), `project.rs`, `check.rs` | the YAML, the kinds `map` and `tiles`, findings |
| `examples/first-bounce/levels/` | a small map and tile set |
| `AGENTS.md` | one row in "Where things are", and the crate's name in the licence rule |
| the template's `AGENTS.md` and a new skill `maps` | the format for agents |

**Never let it depend on `strobe-core`**: it ships inside people's games. It must also build for `wasm32-unknown-unknown` (check with `cargo check -p strobe-map --target wasm32-unknown-unknown`; when the target is not installed, say so).

## The map

`levels/hill.map.yaml`:

```yaml
strobe: 1
name: Hill
size: [8, 5]
view: {kind: iso, size: [64, 32], up: 16}
tiles: levels/meadow.tiles.csv
heights: |
  00000000
  00011100
  00012100
  00011100
  00000000
layers:
  ground:
    name: Ground
    legend: {g: grass, w: water, r: road}
    rows: |
      ggggggww
      ggggggww
      rrrrgggw
      gggrgggg
      gggrgggg
  things:
    name: Things
    legend: {t: tree, H: house}
    rows: |
      t.......
      ....t...
      ........
      H.......
objects:
  start: {clip: library/Hero.clip.yaml, at: [1, 2]}
  coin-1: {clip: library/Coin.clip.yaml, at: [4.5, 1.5], set: {worth: 5}}
  way-in: {kind: start, at: [1, 3], data: {side: player, order: 1}}
  trap: {kind: danger, at: [5, 2], covers: [2, 1], data: {damage: 10, stops: "@coin-1"}}
```

- `size` is columns and rows, at most 1024 by 1024. All layers together hold at most 4 million cells, and there are at most 32 layers.
- `view`: `kind` `square` or `iso`; `size` is the width and height of one tile on the screen, in scene units; `up` is how far one height is up. The names are those of the drawing grid (plan 132), so a tile drawn on that grid fits the map. Changing it changes nothing else in the file.
- `heights`: one character for each cell, `0` to `9` then `a` to `z` (35). Left out: all 0. One set for the whole map.
- `layers` and `objects` go by their `id`; the order in the file counts, the first layer is at the bottom.
- `rows`: one character is one cell, first row first. **A dot is empty,** and so is a space. (Dots, because a YAML block whose first line begins with spaces is read wrongly, and because language models lose count of spaces.) Rows and lines may be shorter than the map: the rest is empty. Longer is an error. Writing gives every row its full width and leaves empty last rows out.
- `legend`: any single character but a dot, a space, a quote or a backslash, to a tile's name. The names of a legend are words as written (`read_words`, 062): `y`, `n` and `1` are letters, not yes, no and a number. Signs such as `#` and `*` need quotes in YAML, so letters and digits come first. A character may be a letter of any script, so there is room for thousands. In memory a cell is a `u16`: 0 is empty, otherwise a place in the layer's list of tile names.
- A tile that covers more than one cell stands in the file at its **first cell**: the smallest column and row. The other cells it covers are empty in that layer.
- `hidden` and `locked` on a layer, left out when false.
- `objects`: clips at a place, or **places** when `clip` is left out: where somebody starts, a trap, a goal. Nothing of them is seen in the game. `at` is column and row and may have a fraction; `[1, 2]` is the **middle** of that tile. `set` is as on a clip instance. `high` (a number of steps) lifts it above the ground. `name` is what code calls it; left out, the `id` is. `kind`: a word for what it is, such as `start`; game code finds things by it. What a kind looks like and has comes with 922 and 942, in a file of its own; here it is only a word. `covers`: how many columns and rows it takes, `at` being the middle of its first cell; left out for a place: one cell.
- `data`, on the map and on an object: a plain list of names to text, numbers or yes and no, for the game's own use. A text that begins with `@` and an id is a **link** to another object; a text that should begin with `@` is written `@@`.
- Unknown fields are errors, as in scenes. `strobe` is the version, 1.

## The tile set

A table, so that it opens in the table view and in any spreadsheet. `levels/meadow.tiles.csv`:

```
tile,letter,show,covers,high,slope,walk,cost
grass,g,library/tiles/Grass.clip.yaml,,,,yes,1
water,w,library/tiles/Water.clip.yaml,,,,no,
road,r,library/tiles/road.png,,,,yes,0.5
ramp-north,n,library/tiles/ramp-n.png,,,north,yes,2
tree,t,library/tiles/tree.png,,3,,no,
house,H,library/tiles/house.png,3x2,4,,no,
```

| Column | Meaning |
|---|---|
| `tile` | its name; must be there, letters, digits and dashes |
| `letter` | the character a new map uses for it |
| `show` | a clip, a PNG or an SVG from the library |
| `covers` | columns by rows; empty is `1x1`, at most 16x16 |
| `high` | how many steps tall it is, for what is in front; empty is 0, flat |
| `slope` | `north`, `east`, `south`, `west`: the side that is one step higher |
| `set` | settings for a clip in `show`: `look=water; tone=#336699`. So many tiles can come from **one** clip with a choice (060), as imported games have them |
| `dx`, `dy` | moves the picture, in scene units |

Every other column belongs to the game. Values become yes or no (`yes`, `no`, `true`, `false`), numbers, or text; empty means not set. North is towards smaller rows, east towards larger columns.

The CSV is read by `strobe-table`'s `Table::read` (545). Do not write a second reader.

## The crate's functions

```rust
impl Map {
    pub fn from_value(v: &Value) -> Result<Map, Bad>;      // checks everything that this one file can tell
    pub fn to_value(&self) -> Value;                       // the same map always gives the same value
    pub fn parse(json: &str) -> Result<Map, String>;       // for a finished game: the packed form
    pub fn get(&self, layer: usize, col: i32, row: i32) -> Option<&str>;   // outside: None
    pub fn height(&self, col: i32, row: i32) -> u8;        // outside: 0
}
pub struct Bad { pub at: Vec<String>, pub says: String } // at: layers, ground, rows. strobe-core finds the line
impl TileSet { pub fn parse(csv: &str) -> Result<TileSet, String>; pub fn get(&self, name: &str) -> Option<&Tile>; }
impl Tile { pub fn value(&self, name: &str) -> Option<&Value>; }        // any column
impl View {
    pub fn to_screen(&self, col: f32, row: f32, high: f32) -> [f32; 2];
    pub fn to_ground(&self, p: [f32; 2]) -> [f32; 2];      // column and row at height 0, with fractions
    pub fn corners(&self, col: i32, row: i32, high: f32) -> [[f32; 2]; 4];
}
/// The tile whose top is under a point, with heights and slopes: the one in front wins.
pub fn tile_at(map: &Map, tiles: &TileSet, p: [f32; 2]) -> Option<(i32, i32)>;
/// How high the ground is at a place, with a fraction on slopes.
pub fn ground(map: &Map, tiles: &TileSet, col: f32, row: f32) -> f32;
```

With tile width W, height H and step S, whole numbers being the **middle** of a tile:

- Square: `x = (col + 0.5) * W`, `y = (row + 0.5) * H - high * S`.
- Isometric: `x = (col - row) * W / 2`, `y = (col + row + 1) * H / 2 - high * S`. Tile (0, 0) has its upper corner at the origin. Going back at height 0: `col = x / W + y / H - 0.5`, `row = y / H - x / W - 0.5`.

`tile_at`: a point can only be on tiles along one line towards the viewer. For each height h from the highest in the map down to 0, take `to_ground` of the point moved down by `h * S`, round, and accept the tile if its top at that height holds the point (for slopes, test the four-cornered top as two triangles). Of all accepted, the nearest to the viewer wins: the largest `col + row`, or the largest row in the square view. Sides of cliffs count as the tile they belong to.

## Broken and hostile files

Maps from strangers go through `yaml::read_words` and `from_value`, or `parse`. Both must answer with a sentence, never panic, never take more than 100 MB or a second: refuse text over 8 MB before reading it, check `size` before making anything, and use checked sums.

## In strobe-core

**The YAML is read and written here,** not in `strobe-map`, which ships in games (`docs/design/settings.md`, "YAML files that are part of the work"). New `src/maps.rs`: `read_map(text) -> Result<Map, Wrong>` with the line of a mistake; for a row its own line, not that of `rows`. `map_text(map: &Map, old: Option<&str>) -> Result<String, Wrong>`: without `old` the whole file in the form above; with it only what differs is changed, through `yaml::set_all`, a layer's `rows` as one piece, so comments stay. Everything that opens a map of a project (check, the window, playing, 570 and 920) goes through `Project::map(path)`.

`kind()`: `.map.yaml` is `map`, `.tiles.csv` is `tiles` (opens as a table). `misplaced`: both belong in `levels/`. `strobe check` reads every map and says: does not load; a legend name that the tile set does not have; a `show` or `clip` that does not exist; two wide tiles on one cell in one layer; an object outside the map; a link to an object that is not there; an object's or a tile's `set` that the clip does not have (use the function plan 060 made for instances).

## Tests

1. The example goes through `read_map` and `map_text` and is the same text; also with comments, and one changed cell changes one line. Through `to_value`, JSON and `parse`: the same map.
2. Each rule above has a wrong file, and the message names the layer and the place: "Ground, row 3 has 9 tiles, but the map is 8 wide."
3. `to_screen` then `to_ground` gives the place back for both views; (0,0), (1,0), (0,1) by hand: with 64 by 32 they are at (0,16), (32,32), (-32,32).
4. `tile_at` against a slow method that tests every tile front to back, for 500 random points on 50 random maps with heights and slopes.
5. `ground` in the middle of a slope is half a step.
6. 20,000 broken files: take the example, as YAML and in its packed form, and change, cut or double random bytes. No panic, no answer slower than 50 ms.
7. `strobe check` on the example project prints nothing.

## The guide for agents

Skill `maps` in the template: the two files above, how rows line up with columns, that north is up in the rows and up-right on an isometric screen, that a dot is an empty cell, that start places and goals are places among the objects and not letters or numbers in `data`, and "count the characters in a row before you save, then run `strobe check`", which names the row and by how much it is wrong.

## Left out

Drawing (920), ways and reach (912), changing maps (915), edges (940), maps without end, six-cornered tiles.
