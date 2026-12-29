//! The strobe command as a library. `tools` is the list of what it can do; `shell` is how one types it.
#[macro_use]
mod out;
mod completions;
pub mod connect;
pub mod doctor;
pub mod flash;
pub mod history;
mod map;
pub mod mcp;
mod notes;
mod play;
mod prime;
pub mod render;
mod saves;
pub mod settings;
pub mod shell;
pub mod skill;
mod test;
mod to_yaml;
pub mod tools;
pub mod window;
pub mod words;

use std::path::Path;
use strobe_core::Project;

/// Says what opening a project changed in it. Not among the answers, which programs read.
fn told(p: Project) -> Project { if let Some(news) = p.news() { out::complain(&news); } p }

/// Opens the project that a file or folder is in, for every command.
fn around(path: &Path) -> Result<Project, String> { Project::around(path).map(told) }
