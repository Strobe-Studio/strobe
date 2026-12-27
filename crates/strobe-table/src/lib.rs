//! Tables of numbers and words. A text goes in and cells come out. It opens no files and needs nothing else.
mod csv;

pub use csv::{Table, Value};
