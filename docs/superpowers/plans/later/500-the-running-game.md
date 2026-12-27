# The running game: clips that live
<!-- dangle: depends=490 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Today a clip's frame is worked out from the scene's frame number (`play.rs` of plan 050). That is right for films, scrubbing and video, and stays. A game needs clips that stop, jump, move and appear on their own. This plan makes `crates/strobe-game` (Apache-2.0): the state of a running game, moved on in fixed steps, and drawn. No code and no input yet.

Files: new `crates/strobe-game/Cargo.toml`, `LICENSE`, `src/lib.rs`, `src/world.rs`, `src/node.rs`, `tests/world.rs`; `crates/strobe-player/src/paint.rs`, `play.rs`, `format.rs` (the reserved names only), `lib.rs`; `AGENTS.md`.

Dependencies: `strobe-player`, `serde`, `serde_json`. Nothing that opens files, windows or speakers.

## Types

```rust
/// An instance that is on the stage. 0 is the scene itself. Numbers are not used again while a scene is open.
pub type Id = u32;

/// Where files come from: a project, or a packed game.
pub trait Files {
    /// A scene or clip, read and checked. Err says why not.
    fn scene(&mut self, path: &str) -> Result<Arc<Scene>, String>;
    /// What is needed to draw it, now or as soon as it is there.
    fn library(&mut self, path: &str) -> &Library;
}

pub struct World { /* scene, nodes, step length, news */ }
impl World {
    pub fn open(files: Box<dyn Files>, scene: &str, step: u32) -> Result<World, String>;
    /// One step: timelines move on, instances come and go.
    pub fn step(&mut self);
    /// What happened since the last call, in order.
    pub fn news(&mut self) -> Vec<News>;
    pub fn paint(&mut self, p: &mut Painter, w: f32, h: f32);
    pub fn get(&self, id: Id, what: Prop) -> f64;
    pub fn set(&mut self, id: Id, what: Prop, to: f64) -> Result<(), String>;
    pub fn play(&mut self, id: Id, from: From, how: How) -> Result<(), String>;
    pub fn stop(&mut self, id: Id);
    pub fn child(&self, id: Id, name: &str) -> Option<Id>;
    pub fn children(&self, id: Id) -> Vec<Id>;       // as drawn, back to front
    pub fn values(&self, id: Id) -> &Values;
    pub fn set_value(&mut self, id: Id, name: &str, to: Value) -> Result<(), String>;
}
#[repr(u8)] pub enum Prop { X, Y, W, H, Scale, Turn, Alpha, Visible, Depth, Frame, Playing, Off }
pub enum From { Here, Frame(u32), Label(String) }
pub struct How { pub run: bool, pub once: bool, pub then: Option<String> }
pub enum News { New { id: Id, file: String, holder: Id, name: Option<String> }, Gone(Id), End { id: Id, label: Option<String> }, Trouble(String) }
```

A **node** holds: its file, holder, the shape id it came from (or none, when added by code later), name, clock (frame, part, once, then, running, time left over), what code has set (one bit for each `Prop` and the value), values of its settings, and its children by layer.

## Rules

**Coming and going.** For each node's frame, look at what its layers show (`shapes_at`, with nested groups). An instance is the same one as in the step before when the holder, the layer, the shape id and `src` are the same. New ones get `News::New`, outer before inner, back to front, and start their own timeline at `first`. Ones no longer there get `News::Gone`, inner before outer. An invisible or hidden layer in the file still has its instances: code may show them. A shape that is on the last frame and on the first stays the same when the timeline repeats.

**Clocks.** Each running node has its own frames a second, from its file. In a step it gains `fps / step` frames; keep the rest as a fraction in `f64`, and add up whole numbers so that 24 frames a second is exactly 24 after 60 steps. A node may pass several frames in one step; it visits each one (a call on it must not be lost, 505), at most one round. `follow` instances take their frame from the holder as in `play.rs`; `hold` stay. `play` or `goto` on one of these makes it run on its own from then on.

**Parts and labels.** `play` with a label plays from the label to the frame before the next label (`play::part`), and repeats that part. `once` stops on the last frame of it and gives `News::End`; `then` goes on with another label, repeating. `From::Frame` and `From::Here` play on through everything to the end of the timeline and repeat. A clip with a label `up` begins in that part (050). With `run: false` it goes there and stands. An unknown label: `library/Ball.clip.json has no label "sqash". It has idle and squash.` A frame out of range: the nearest one.

The scene is a node like others: it plays and repeats by itself.

**Place.** `X` and `Y` are where the pivot is, in the holder's coordinates: `x + w * pivot[0]`, `y + h * pivot[1]`, pivot 0.5 when unset. `Scale` reads `w` against the clip's own width and sets both sides, 1 being its own size. `Turn` is `rot`. `Alpha` multiplies nothing: it is the shape's `opacity`. For the scene (0): `X`, `Y` 0, size as the stage; setting place or size of it is an error, "A scene cannot be moved. Put the things in a clip and move that."

**Who decides.** A property that code has set keeps that value until the node goes. Everything else keeps following the timeline, tweens included. The effective shape is the timeline's shape with the set properties put over it.

**Settings.** `values` gives what `settings::values` gives, with what code has set on top. The scene has settings too (210): `set_value` on node 0 changes `{score}` in its texts. Draw with the way of `Painter::scene_with`. A clip that grows with its text (220) grows when code changes the text. `set_value` checks the name and type by the clip's list: `Button has no setting "lable". It has label, color and icon.`; `label takes text, not a number.` Passed-on settings (`tie: set.x`) of nodes inside follow at once.

**Depth.** Children of one holder that have `Depth` set (by code) are sorted by it, equal ones in their order; the group of them is drawn where the first of them would have been.

**Order.** Everything that walks the tree walks it outer before inner, layers back to front, shapes back to front. `children` gives that order. Do not use a `HashMap` where its order could show.

## Drawing

`Painter::scene` keeps its behaviour. Add in `paint.rs` a second way in, which shares all drawing with the first:

```rust
/// Says what an instance shows, in place of the clock worked out from the frame.
pub trait Living {
    /// "holder" is what is being drawn, "shape" an instance in it. None: draw nothing.
    fn node(&self, holder: u32, shape: &Shape) -> Option<Shown<'_>>;
    /// Instances to draw in this holder that no layer has, or that are sorted: after which layer, and what.
    fn extra(&self, holder: u32) -> &[(usize, u32)];
}
pub struct Shown<'a> { pub id: u32, pub frame: u32, pub shape: Cow<'a, Shape>, pub clip: &'a Scene, pub values: &'a Values }
pub fn living(&mut self, root: &dyn Living, scene: &Scene, frame: u32, library: &Library)
```

Change the names or the cut if the code after 020 to 190 asks for it; what counts is that there is **one** function that draws a clip's layers, used by both, and that a scene in which code has changed nothing looks the same through both.

## Reserved names

A clip's setting or an instance may not be called like something the code already has. Extend the list that plan 060 made in `format.rs` (setting names) to: `x y w h scale turn alpha visible depth frame part playing name scene parent data play stop goto on off sound add remove touches contains all move walk toScene fromScene to from wait ended next halt tell start update set restart constructor` and `onPress onRelease onOver onOut onEnd onRemove onArrive`. `label` is not among them, because buttons use it for their words: the label a timeline is in is called `part`. To keep old files opening, reading does **not** fail for the names added here: `strobe check` reports them ("The setting depth in Button has the name of something every clip has. Choose another name."), and only the names of 060 stay an error.

Instance names are free text. Only those that are a valid name in code (a letter or `_`, then letters, digits, `_`) can be reached by it. Two in the same holder with one name on the same frame: the one in front wins, and `strobe check` says so.

## Tests (`tests/world.rs`)

With files made in memory:

- 60 steps a second, a clip of 12 and a scene of 24: after 60 steps they have moved 12 and 24 frames; after 6,000 too, exactly.
- Without any call, for 200 steps of the test project of plan 050 (own, follow, hold, once, nested), the frames equal those of `play.rs` for the same time. This is the most important test.
- An instance on frames 1 to 10 of 20: `New` once, `Gone` at 11, a new number at the next round. One that is on every key keeps its number.
- `play("squash", once, then idle)`: frames, one `End`, then idle round and round.
- `x` set by code stays while the tween goes on turning it; after the instance has gone and come back it is the timeline's again.
- A button passes `okLabel` on; setting it on the dialog changes the inner one.
- Depth 3, 1, 2 is drawn 1, 2, 3; a thing without depth stays where it was.
- Each message.
- Two runs of 1,000 steps give the same `news`.
- Painting `examples/first-bounce` through `World` after 20 steps gives the same vertices as `Painter::scene` at the same frame.
- 1,000 instances, 600 steps, in a release build: under 1 ms a step. Print the time; do not fail on it.

## Left out

Input, buttons, code, adding and removing instances by code (520), sound, the window, changing scenes.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game -p strobe-player`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
