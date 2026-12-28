//! A project's game code: finds the files, takes the types out and follows the imports, which gives JavaScript
//! modules that a browser and QuickJS can run. Every mistake has its line and column in the user's own file.
//! It also plays a game by a script, play.rs, and runs all tests of a project, tests.rs.
pub mod modules;
pub mod open;
pub mod play;
pub mod strip;
pub mod tests;

pub use modules::{Module, Program, program, with_tests};
pub use open::{open, open_live, open_with};
pub use play::{Report, play, play_text};
pub use strip::{Wrong, strip};
