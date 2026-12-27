//! A project's game code: finds the files, takes the types out and follows the imports, which gives JavaScript
//! modules that a browser and QuickJS can run. Every mistake has its line and column in the user's own file.
//! It also plays a game by a script: play.rs.
pub mod modules;
pub mod open;
pub mod play;
pub mod strip;

pub use modules::{Module, Program, program};
pub use open::{open, open_live, open_with};
pub use play::{Report, play};
pub use strip::{Wrong, strip};
