//! Everything Strobe does, without a window: projects, editing, undo, saving.
//! The app sends it commands, and the command line and MCP server will send the same ones.
pub mod editor;
pub mod project;

pub use editor::{Command, Editor, fit};
pub use project::Project;
