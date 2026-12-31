//! What a map may be: its limits, and the problems of a map against them. `reach` and `can_walk` are re-exported here,
//! so that later plans find them in one place. Nobody writes a second.
use crate::{Map, TileSet};

pub use crate::reach::{Reach, Step, can_walk, reach, usual};

/// What a map may be: how big it can get, which tiles and layers it may hold, and how many objects of each kind there
/// may be. `None` leaves that free.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most columns and rows the map may have.
    pub size: [u32; 2],
    /// The tiles a map may hold, when there is a list of them.
    pub tiles: Option<Vec<String>>,
    /// The layers a map may hold, by their ids, when there is a list of them.
    pub layers: Option<Vec<String>>,
    /// For each kind of object: its name, the least and the most there may be of it.
    pub objects: Option<Vec<(String, u32, u32)>>,
}

/// What is wrong with a map against the limits. `at` is the cell it is at, when there is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem { pub at: Option<[i32; 2]>, pub says: String }

/// What a map breaks of the limits, and what it is still missing. Each says what happened; the ones that can, say where.
pub fn problems(map: &Map, tiles: &TileSet, limits: &Limits) -> Vec<Problem> {
    let mut out = vec![];
    if map.size[0] > limits.size[0] || map.size[1] > limits.size[1] {
        out.push(Problem { at: None, says: format!("The map is {} by {}, and the limits say {} by {} at most. Make the map smaller.", map.size[0], map.size[1], limits.size[0], limits.size[1]) });
    }
    // A tile the tile set does not know is said once per layer, whether or not there is a list of tiles.
    for layer in &map.layers {
        for (_, name) in layer.legend() {
            if tiles.get(name).is_none() { out.push(Problem { at: None, says: format!("The layer \"{}\" has a tile \"{name}\" that the tile set does not know.", layer.called()) }); }
        }
    }
    if let Some(allowed) = &limits.tiles {
        // Each tile a map may not have is said once, at the first cell it stands in.
        let mut said = std::collections::HashSet::new();
        for (li, _) in map.layers.iter().enumerate() {
            for (row, col) in (0..map.size[1]).flat_map(|r| (0..map.size[0]).map(move |c| (r, c))) {
                let Some(name) = map.get(li, col as i32, row as i32) else { continue };
                if !said.insert((li, name)) || allowed.iter().any(|t| t == name) { continue }
                out.push(Problem { at: Some([col as i32, row as i32]), says: format!("\"{name}\" is not one of the tiles this map may have.") });
            }
        }
    }
    if let Some(allowed) = &limits.layers {
        for layer in &map.layers {
            if !allowed.iter().any(|id| id == &layer.id) {
                out.push(Problem { at: None, says: format!("The layer \"{}\" is not one of the layers this map may have.", layer.called()) });
            }
        }
    }
    if let Some(wanted) = &limits.objects {
        for (kind, least, most) in wanted {
            let count = map.objects.iter().filter(|o| o.kind.as_deref() == Some(kind.as_str())).count() as u32;
            if count < *least {
                out.push(Problem { at: None, says: if *least == 1 { format!("The map needs one {kind}.") } else { format!("The map needs {least} {kind}s.") } });
            }
            if count > *most {
                out.push(Problem { at: None, says: format!("The map has {count} {kind}s, and the limits say {most} at most.") });
            }
        }
    }
    out
}