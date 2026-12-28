//! A scene's sounds: files read into memory, mixed by one set of rules, and played along with the picture.
//!
//! The speaker and a rendered video both ask a `Mix`, so they sound the same. The readers for MP3, OGG, FLAC and WAV
//! are part of the program: nothing has to be installed on the system.
pub mod mix;
#[cfg(all(feature = "cpal", target_os = "linux"))]
mod out;
#[cfg(feature = "cpal")]
mod speaker;
pub mod take;
pub mod voice;

pub use mix::{Cue, Mix, cues};
#[cfg(feature = "cpal")]
pub use speaker::{File, Speaker};
pub use take::{Take, Takes};
pub use voice::{How, Tuning, Voice};
