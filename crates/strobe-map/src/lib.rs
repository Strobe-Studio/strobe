//! Maps made of tiles: what a map and a tile set hold, and where a tile is on the screen. Nothing is drawn here, and no
//! files are opened. A map is written by hand as YAML, which `strobe-core` reads; a finished game has it as JSON.
mod format;
mod tiles;
mod view;

pub use format::{Bad, Data, Layer, MAX_TEXT, MAX_VALUES, Map, Object, letter};
pub use tiles::{Side, Tile, TileSet};
pub use view::{Look, View, ground, tile_at};
