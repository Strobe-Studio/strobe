# The player as a program
<!-- dangle: depends=460 -->

Read first: `AGENTS.md`, `docs/design/publish.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`crates/strobe-desktop` (Apache-2.0): a program that opens a `game.strobe` in a window of its own and plays it with sound, on Windows, Mac and Linux. It has no editor, no browser and no nsh in it. Adding a game to it without Rust is plan 480.

Files: new `crates/strobe-desktop/Cargo.toml`, `src/main.rs`, `src/lib.rs`, `src/shell.rs`, `LICENSE`, `tests/play.rs`; `crates/strobe-sound/src/lib.rs` (sounds from memory); `AGENTS.md`; `Cargo.lock`.

Dependencies: `strobe-player`, `strobe-pack`, `strobe-gpu`, `strobe-sound`, `winit = "0.30"` (Apache-2.0; the newest finished version is 0.30.13, 0.31 is a beta), `pollster`. `wgpu` is the workspace's version, taken through `strobe_gpu::wgpu`.

## Apart

`src/lib.rs` holds everything that needs no window, so it can be tested:

```rust
/// A game that is playing: which scene, which frame, and how it looks.
pub struct Playing { /* Reader, Scene, Library, Painter, clock */ }
impl Playing {
    pub fn open(bytes: Vec<u8>) -> Result<Self, String>;
    pub fn game(&self) -> &strobe_pack::Game;
    /// Goes on by this much time. True when there is a new picture to draw.
    pub fn pass(&mut self, seconds: f64) -> bool;
    pub fn paint(&mut self, width: u32, height: u32) -> &mut Painter;
    pub fn sounds(&mut self) -> Vec<Sounding>;      // what starts now: file, place in it, delay
}
/// Finds the game: a path on the command line, else in the program, else beside it.
pub fn find() -> Result<Vec<u8>, String>;
```

`find`, in this order: the first argument that does not begin with `-`; the end of the program's own file (480 defines the form; leave a function `inside() -> Option<Vec<u8>>` that answers `None`); on a Mac `../Resources/game.strobe`; `game.strobe` beside the program. None: "There is no game here. Put game.strobe beside this program."

Share what is the same with `strobe-web`'s Rust side (reading a scene and its drawings from a `Reader`, only when needed). If 420 has landed and keeps that in `strobe-web`, move it to `strobe-player` behind a feature or to a module that takes a `Fn(&str) -> Option<&[u8]>`; do not copy it. If not, write it so in `strobe-player` as `load.rs`: 420 will find it there.

## The window (`src/shell.rs`)

- Title: the game's name. Size: the stage's, at most 80 % of the screen, at least 320 wide. Free to resize; the picture keeps its shape, with bars in the background colour.
- `wgpu`: Vulkan, Metal, DX12, and GL as a fallback. Choose the surface format that is **not** sRGB, as `Board` works with plain colours; the picture must match `strobe render`. `PresentMode::AutoVsync`. On `Lost` or `Outdated` configure again, on `Timeout` skip the picture.
- Time from `Instant`, frame from the clock. Draw only when something changed, else wait (`ControlFlow::WaitUntil`).
- Out of focus it goes on; minimised it pauses, sound too.
- Keys of the player itself: Alt+Enter, and Ctrl+Cmd+F on a Mac, for full screen; Escape leaves full screen, and never closes; the system's own keys for closing. **No function keys.** Without code: Space pauses, left and right move by a second.
- The mouse pointer hides after 2 seconds without movement in full screen.
- No graphics card that works: a message window with one sentence, then exit code 1. Use `rfd = "0.18"` (MIT) with `default-features = false` and the `xdg-portal` way on Linux, so no GTK is linked. In any case the sentence goes to stderr too.
- Windows: `#![windows_subsystem = "windows"]` in release builds, so no black window opens. Windows and Mac: it is aware of screens with many pixels.

## Sound from memory

Since plan 300 the speaker plays a `Mix`, which asks a function `load(&str) -> Result<(Arc<Take>, Tuning), String>` for its sounds. Give it one that reads from the pack: `take::read(bytes)` and the settings file beside it; songs through 340's and 350's code with `music/instruments.sf2` from the pack (here a song is worked out whole, unlike in browsers, 355). The licence notice for the instruments is 480's. Take the way `strobe-native` fills `Takes` in the background and make it take bytes instead of a path; the window's use stays as it is. Before the first picture wait at most a second for the start scene's sounds. When speakers cannot be opened, the game plays without sound and says so on stderr.

## Small

A profile in the root `Cargo.toml`:

```toml
[profile.player]
inherits = "release"
lto = "fat"
codegen-units = 1
strip = true
```

`panic` stays as it is, so a panic can still be told to the player: a hook shows "The game stopped: …" in the message window. `cargo build -p strobe-desktop --profile player`. Say the size in your report; 10 to 15 MB is expected, most of it `wgpu`. On Linux check with `ldd` that only libraries are needed that every desktop has (libc, libm, libgcc_s); Wayland, X11, Vulkan and PulseAudio are opened while running.

## Tests

`tests/play.rs`, without a window: open a packed `first-bounce` (use `strobe-publish` only as a dev-dependency); `pass(0.5)` gives frame 13; the bounce starts there once; after 2 seconds it repeats and the bounce comes again; `paint` gives what `Painter::scene` gives for the frame; a broken file gives the sentence.

With a window, by a flag for tests: `--shot <file.png> --after <seconds>` draws into its real window, saves what was drawn, and ends. Run it as `STROBE_MUTE=1 scripts/hidden.sh target/debug/strobe-player game.strobe --shot .nsh/shots/native.png --after 1` and compare the picture with `strobe render` of the same frame. **Never open a window without `scripts/hidden.sh`.** `STROBE_MUTE=1` works as in the editor. Add this to `scripts/test.sh`, so the gate opens the real thing.

`cargo tree -p strobe-desktop` shows no `strobe-core` and no `gtk`.

You can only try Linux. Build for Windows with `cargo check -p strobe-desktop --target x86_64-pc-windows-gnu` if that target is installed; otherwise say that Windows and Mac are not tried.

## Left out

Putting the game into the program, icons, signing (480), code, gamepads (515, 537), saving, phones.

## When you are done

- Quick check while working: `cargo test -q -p strobe-desktop -p strobe-sound`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
