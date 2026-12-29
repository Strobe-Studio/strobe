//! The part of Strobe that ships inside finished work: the scene format, the
//! in-betweens and the drawing. It knows nothing about editing.
pub mod art;
pub mod clock;
pub mod format;
pub mod hit;
pub mod map;
mod merge;
pub mod names;
pub mod paint;
pub mod picture;
pub mod play;
pub mod settings;
pub mod text;
pub mod tween;
pub mod words;

pub use lyon::math::{Transform, point};
pub use art::{Art, Library};
pub use format::{Action, Blend, Ease, Edge, FrameCall, Key, Kind, Layer, Play, Resize, Scene, Shape};
pub use paint::{Living, Painter, Shown, Step, Vertex};
pub use map::{Mark, Placed, Sign};
pub use picture::Picture;
pub use play::Now;
pub use strobe_map;
pub use text::{Fonts, Letters, Styles};
pub use settings::{Setting, Type, Values};
