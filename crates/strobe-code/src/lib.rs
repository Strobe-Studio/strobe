//! A project's game code: finds the files, takes the types out and follows the imports, which gives JavaScript
//! modules that a browser and QuickJS can run. Every mistake has its line and column in the user's own file.
pub mod modules;
pub mod open;
pub mod strip;

pub use modules::{Module, Program, program};
pub use open::{open, open_live};
pub use strip::{Wrong, strip};
