//! Maps made of tiles: what a map and a tile set hold, where a tile is on the screen, what is in front, and what can be
//! reached and seen. Nothing is drawn here, and no files are opened. A map is written by hand as YAML, which `strobe-core` reads; a finished game has it as JSON.
pub mod check;
#[cfg(feature = "edit")]
mod edit;
mod format;
mod order;
mod overlay;
mod path;
mod reach;
mod sight;
#[cfg(feature = "edit")]
mod shapes;
mod tiles;
mod view;

#[cfg(feature = "edit")]
pub use edit::{Cells, Change, MapEditor, Stamp, StampObject};

pub use check::{Limits, Problem, problems};
pub use format::{Bad, Data, Layer, MAX_TEXT, MAX_VALUES, Map, Object, letter};
pub use order::{Item, order, weave};
pub use overlay::{MOST_WORDS, Overlay, Seen, overlay, tile_over, value, words};
pub use path::{How, path, path_by};
pub use reach::{Reach, Step, can_walk, reach, usual};
pub use sight::{hides, sees};
pub use tiles::{Side, Tile, TileSet};
pub use view::{Look, View, ground, slope, tile_at};
