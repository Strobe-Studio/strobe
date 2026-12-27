# The game file: reading and writing game.strobe
<!-- dangle: depends=392 -->

Read first: `AGENTS.md`, `docs/design/publish.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A new crate, `crates/strobe-pack` (Apache-2.0), that writes and reads the container described under "game.strobe" in `docs/design/publish.md`. It moves bytes and names. It does not know what a scene is. Collecting a project's files is plan 410.

Files: new `crates/strobe-pack/Cargo.toml`, `src/lib.rs`, `src/read.rs`, `src/write.rs`, `LICENSE` (a copy of `crates/strobe-player/LICENSE`), `tests/pack.rs`, `tests/old/v1.strobe`; `AGENTS.md` (one row in "Where things are", and the crate's name in the licence rule).

Dependencies: `serde` (derive), `serde_json`, `miniz_oxide = "0.9"` with its default features (MIT, plain Rust, works in WebAssembly). No others. The workspace takes `crates/*` by itself.

## The form

```
0   b"STROBE"
6   u16 LE   format version, now 1
8   u32 LE   length of the packed index
12  index    JSON, raw deflate
…   parts    one after another, no gaps
```

```json
{ "game": { "name": "First bounce", "id": "first-bounce", "start": "scenes/first-bounce.scene.json",
            "size": [1280, 720], "background": "#fde7c3", "step": 60 },
  "needs": [],
  "ready": 1,
  "parts": [ { "size": 5120, "raw": 20480 }, { "size": 44144 } ],
  "files": [ ["scenes/first-bounce.scene.json", 0, 0, 2211], ["audio/bounce.wav", 1, 0, 44144] ] }
```

- `parts[].size` is the size in the file. With `raw`, the part is packed with raw deflate and `raw` is its size unpacked.
- `files`: name, number of the part, start and length in the **unpacked** part.
- `ready`: how many parts, from the first, are enough to begin.
- Unknown fields are ignored when reading (**no** `deny_unknown_fields` here): a later version may add some that do not matter. Whatever matters goes into `needs`.

## Types

```rust
pub const VERSION: u16 = 1;
/// What this build of the player can do. A game that needs more is refused.
pub const KNOWN: &[&str] = &[];            // later plans add "code" and so on

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game { pub name: String, pub id: String, pub start: String, pub size: [f32; 2], pub background: String,
    #[serde(default = "sixty")] pub step: u32 }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part { pub size: u32, #[serde(default, skip_serializing_if = "Option::is_none")] pub raw: Option<u32> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Index { pub game: Game, #[serde(default)] pub needs: Vec<String>, pub ready: u32, pub parts: Vec<Part>, pub files: Vec<(String, u32, u32, u32)> }
```

### write.rs

```rust
pub struct File { pub name: String, pub data: Vec<u8>, /** Packed already: MP3, PNG and such. */ pub packed: bool }
/// Writes a game. "first" and "rest" are in the order they are needed; everything in "first" is needed to begin.
pub fn write(game: Game, needs: Vec<String>, first: Vec<File>, rest: Vec<File>) -> Result<Vec<u8>, String>
```

1. Within `first`, then within `rest`, files that are not `packed` are gathered in the order given into parts of at least 64 KB and at most 1 MB unpacked (a single larger file is a part of its own). A `packed` file is a part of its own. A part never holds files of both lists. Keep the order of parts as the order of their first file.
2. Pack with `miniz_oxide::deflate::compress_to_vec(&data, 9)`. When the result is not smaller, store it without `raw`.
3. `ready` is the number of parts from `first`.
4. The same input gives the same bytes: no dates, no maps with random order.
5. Errors: the same name twice; a name that is empty, begins with `/`, or has `..`, `.` or an empty piece between slashes, or a backslash; more than 4 GB in all.

### read.rs

Made for a file that is still arriving:

```rust
pub struct Reader { /* the index and the parts that are here */ }
impl Reader {
    pub fn new() -> Self;
    /// Takes the next bytes, however they are cut. Says which parts became complete.
    pub fn take(&mut self, bytes: &[u8]) -> Result<Vec<u32>, String>;
    pub fn index(&self) -> Option<&Index>;            // as soon as it is there
    pub fn ready(&self) -> bool;                       // the first parts are here
    pub fn done(&self) -> bool;
    /// How far, 0 to 1. Counted in bytes, by the index.
    pub fn progress(&self) -> f32;
    pub fn has(&self, name: &str) -> bool;
    /// None while it has not arrived.
    pub fn file(&self, name: &str) -> Option<&[u8]>;
    /// Whether the game has this file at all.
    pub fn knows(&self, name: &str) -> bool;
}
/// All at once.
pub fn read(bytes: &[u8]) -> Result<Reader, String>
```

- A part is unpacked once, when its last byte has arrived, with `decompress_to_vec_with_limit(data, raw)`; another size than `raw` is an error. Bytes that came in and are used are let go.
- Names are looked up in a `HashMap` made once.
- **Any bytes at all must end in an error, never a panic, an endless loop or a huge allocation.** Check with `checked_add`: an index of at most 16 MB packed and 64 MB unpacked; a file's part exists; start plus length lies in the part; the names are allowed (same rule as writing); `raw` at most 1 GB; `ready` at most the number of parts. Reserve memory for a part as its bytes come in, not by what the index claims.

Messages, exactly:

| When | Text |
|---|---|
| Other first bytes | `This is not a Strobe game.` |
| Newer version, or a `needs` not in `KNOWN` | `This game was made with a newer Strobe. It needs a newer player.` |
| Anything broken | `This game file is damaged: ` and what |

The version is a promise: raise it only when an older player could not read the container itself. A new ability is a word in `needs`.

## Tests (`tests/pack.rs`)

- Round trip: a text of 200 KB, three small texts, a "packed" file, an empty file. Order, `ready` and every byte are right, and small texts share a part.
- The same bytes given one at a time, and in pieces of 7, give the same. `index()` is there before the parts are, `ready()` before `done()`.
- The same input twice gives the same bytes.
- Every length of a good file cut short, and 20,000 copies with one to three bytes changed by a simple random generator written in the test (no new crate): `read` returns and does not panic. Run the damaged index too: unpack it, change it, pack it again.
- An index that claims `raw: 900000000` with 10 bytes behind it fails at once.
- The messages of the table.
- **The promise:** `tests/old/v1.strobe` is written once by this plan (a test function marked `#[ignore]` makes it; run it once and add the file) and holds a scene, an SVG and a small WAV, taken from `examples/first-bounce` and written into the test's own folder. A test reads each file in `tests/old/` and compares names and lengths with a list in the test. Write at the top of the test: files in `tests/old` are never changed or deleted; when `VERSION` rises, add one.
- `cargo tree -p strobe-pack` has no `strobe-core`.

## Left out

Reading from disk, projects, the command line, anything about scenes, secrets or signatures.

## When you are done

- Quick check while working: `cargo test -q -p strobe-pack`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
