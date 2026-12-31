//! Everything Strobe does, without a window: projects, editing, undo, saving.
//! The app sends it commands, and the command line and MCP server will send the same ones.
pub mod check;
pub mod editor;
pub mod guides;
pub mod history;
pub mod keys;
pub mod letters;
pub mod live;
pub mod look;
pub mod maps;
pub mod models;
pub mod pins;
pub mod project;
pub mod saves;
pub mod scene_text;
pub mod scenes;
pub mod script;
pub mod settings;
pub mod summary;
pub mod terminal;
pub mod web;
pub mod yaml;

pub use check::{Checker, Finding, check};
pub use editor::{Command, Drawing, Editor, fit};
pub use history::History;
pub use live::Live;
pub use look::Look;
pub use maps::{MapFile, Maps};
pub use project::Project;
pub use saves::Saves;
pub use scenes::Scenes;
pub use script::Script;
pub use settings::Settings;
