//! Opens a project's scene as a game with its code.
use crate::{Wrong, program};
use strobe_core::{Live, Project};
use strobe_game::quick::{Game, Halt, Start};

/// Steps in a second.
pub const RATE: u32 = 60;

/// Starts a game whose chance is the same each time, or says all that is wrong with its code. It has to stay on this thread.
pub fn open(project: &Project, scene: &str) -> Result<Game, Vec<Wrong>> { open_with(project, Live::new(project.clone()), scene, Start { seed: Some(1), ..Default::default() }) }

/// A game for somebody who plays it: with files that may be there already, a way to stop its code from another thread, and
/// chance that is another one each time.
pub fn open_live(project: &Project, files: Live, scene: &str, halt: Halt) -> Result<Game, Vec<Wrong>> { open_with(project, files, scene, Start { halt, ..Default::default() }) }

/// The same, begun in any way.
pub fn open_with(project: &Project, files: Live, scene: &str, start: Start) -> Result<Game, Vec<Wrong>> {
    let p = program(project);
    if !p.wrong.is_empty() { return Err(p.wrong) }
    let modules = p.modules.into_iter().map(|m| (m.name, m.code)).collect();
    Game::open_with(Box::new(files), modules, p.classes, scene, RATE, start).map_err(|t| {
        // What is wrong with a scene begins with its path already.
        let says = t.says.strip_prefix(&format!("{}: ", t.path)).unwrap_or(&t.says).to_owned();
        vec![Wrong { path: t.path, line: t.line, column: t.column, says }]
    })
}
