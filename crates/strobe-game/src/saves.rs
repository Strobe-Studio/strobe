//! What a game keeps for the next time, and how much that may be. Where it lies is up to `Files`.
use crate::world::Files;

const MB: usize = 1_000_000;
/// The most bytes of one value, and of all together.
const ONE: usize = MB;
const ALL: usize = 5 * MB;

/// "1.1 MB", never less than it is.
fn size(bytes: usize) -> String { format!("{:.1} MB", (bytes as f64 / MB as f64 * 10.0).ceil() / 10.0) }

/// Keeps a value's JSON. Err: it is too large, which is the game's mistake. Otherwise why it could not be kept, or None.
pub(crate) fn keep(files: &mut dyn Files, name: &str, text: &str) -> Result<Option<String>, String> {
    if text.len() > ONE { return Err(format!("{name} is {}. One saved value may have 1 MB at most.", size(text.len()))) }
    let others: usize = files.kept_names().iter().filter(|n| *n != name).filter_map(|n| files.kept(n)).map(|t| t.len()).sum();
    let all = others + text.len();
    if all > ALL { return Err(format!("With {name}, all saved values are {}. Together they may have 5 MB at most.", size(all))) }
    Ok(files.keep(name, Some(text)).err())
}
