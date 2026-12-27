//! Opens a project's scene as a game with its code.
use crate::{Wrong, program};
use strobe_core::{Live, Project};
use strobe_game::Value;
use strobe_game::quick::{Game, Halt};

/// Steps in a second.
pub const RATE: u32 = 60;

/// Starts a game, or says all that is wrong with its code. It has to stay on this thread.
pub fn open(project: &Project, scene: &str) -> Result<Game, Vec<Wrong>> { open_live(project, Live::new(project.clone()), scene, Halt::default()) }

/// The same with files that may be there already, and with a way to stop its code from another thread.
pub fn open_live(project: &Project, files: Live, scene: &str, halt: Halt) -> Result<Game, Vec<Wrong>> { open_with(project, files, scene, halt, None) }

/// The same for a scene that is given something, as by goto.
pub fn open_with(project: &Project, files: Live, scene: &str, halt: Halt, data: Option<Value>) -> Result<Game, Vec<Wrong>> {
    let p = program(project);
    if !p.wrong.is_empty() { return Err(p.wrong) }
    let modules = p.modules.into_iter().map(|m| (m.name, m.code)).collect();
    Game::open_until(Box::new(files), modules, p.classes, scene, RATE, halt, data).map_err(|t| {
        // What is wrong with a scene begins with its path already.
        let says = t.says.strip_prefix(&format!("{}: ", t.path)).unwrap_or(&t.says).to_owned();
        vec![Wrong { path: t.path, line: t.line, column: t.column, says }]
    })
}
