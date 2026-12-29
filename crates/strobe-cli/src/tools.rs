//! Everything an agent can do to a project, in one list. The shell, its help and MCP follow from it: a new command is one
//! entry in TOOLS and nothing else. How they speak is in docs/design/command-line.md.
use crate::{doctor, flash, history, map, notes, prime, render, saves, settings, skill, window};
use serde_json::{Map, Value, json};
use std::path::PathBuf;
use strobe_core::editor::{Command, EXAMPLES, Editor, command_name};
use strobe_core::project::{CHANGED, Entry, kind, new_scene, slug};
use strobe_core::settings::{ACTIONS, Action, Home, SETTINGS};
use strobe_core::summary::{Difference, difference, head, many, short_frame, short_scene, thousands};
use strobe_core::{Drawing, Project, Settings, check, guides, scene_text};
use strobe_game::hint;
use strobe_player::format::every;
use strobe_player::{Scene, tween::shapes_at};

/// Where a command stands in the help.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group { Look, Change, Make, Play, Agents, SetUp }

impl Group {
    pub const ALL: [Group; 6] = [Group::Look, Group::Change, Group::Make, Group::Play, Group::Agents, Group::SetUp];
    pub fn title(self) -> &'static str { match self { Group::Look => "Look", Group::Change => "Change", Group::Make => "Make", Group::Play => "Play and test", Group::Agents => "Agents", Group::SetUp => "Set up" } }
}

pub struct Tool {
    pub name: &'static str,
    /// One sentence.
    pub about: &'static str,
    /// A JSON Schema. Each field has a sentence, which is also its help in the shell.
    pub input: fn() -> Value,
    /// An input that works on the example project.
    pub example: &'static str,
    pub group: Group,
    /// Whether it writes something.
    pub changes: bool,
    /// Over MCP, a tool of its own. The others are found through `commands`. At most 9.
    pub front: bool,
    /// The fields that may stand without their name in the shell, in order. Of a list, all words that are left.
    pub args: &'static [&'static str],
    /// Examples as one types them.
    pub shell: &'static [&'static str],
    /// The end of its help: what one would otherwise find out by a mistake.
    pub more: &'static str,
    pub run: fn(&Place, Value) -> Result<Answer, Wrong>,
}

/// Where the work happens.
pub struct Place { pub project: Option<Project> }
impl Place {
    pub(crate) fn project(&self) -> Result<&Project, Wrong> { self.project.as_ref().ok_or_else(|| Wrong::new("no-project", "Which project?", Some("Say it with --project <folder>.".into()))) }
}

/// What matters in the text has to be in the data too: some agents are shown only one of them.
#[derive(Debug, Default)]
pub struct Answer { pub text: String, pub data: Option<Value>, pub pictures: Vec<PathBuf>,
    /// It was done, and found something that is not as it should be. The exit code is 1.
    pub found: bool }
impl Answer {
    pub fn new(text: impl Into<String>, data: Value) -> Answer { Answer { text: text.into(), data: Some(data), ..Answer::default() } }
}

/// What went wrong. `code` is for programs and does not change once it is out.
#[derive(Clone, Debug, PartialEq)]
pub struct Wrong { pub code: &'static str, pub message: String, pub hint: Option<String> }

impl Wrong {
    pub fn new(code: &'static str, message: impl Into<String>, hint: Option<String>) -> Wrong { Wrong { code, message: message.into(), hint } }
    /// It was written wrong, which has an exit code of its own.
    pub fn written(message: impl Into<String>, hint: impl Into<String>) -> Wrong { Wrong::new("wrong-value", message, Some(hint.into())) }
    pub fn data(&self) -> Value { json!({ "error": self.code, "message": self.message, "hint": self.hint }) }
    /// 1: it was understood and did not work. 2: it was written wrong.
    pub fn exit(&self) -> i32 { if matches!(self.code, "unknown-command" | "unknown-field" | "missing-field" | "wrong-value") { 2 } else { 1 } }
}
impl From<String> for Wrong { fn from(message: String) -> Wrong { Wrong::new("failed", message, None) } }
impl std::fmt::Display for Wrong {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{}{}", self.message, self.hint.as_ref().map_or(String::new(), |h| format!(" {h}"))) }
}

/// A string field with this holds text, so the shell takes it from a file or the pipe too. It is a word of JSON Schema.
pub const TEXT: &str = "text/plain";

fn schema(needs: &[&str], fields: Value) -> Value { json!({ "type": "object", "properties": fields, "required": needs, "additionalProperties": false }) }

const SCENE: &str = "The scene or clip, such as scenes/first-bounce.scene.yaml.";
const KINDS: [&str; 15] = ["scene", "clip", "doc", "text", "code", "table", "map", "tiles", "image", "sound", "music", "font", "video", "model", "other"];

pub const TOOLS: &[Tool] = &[
    Tool { name: "project", about: "Shows the project's files, documents and scenes, and whether something is wrong.", group: Group::Look, changes: false, front: true,
        input: || schema(&[], json!({})), example: "{}", args: &[],
        shell: &["strobe project", "strobe project --json"],
        more: "A good first command. The project is the one around the folder you are in, or the one that --project names.",
        run: |place, _| Ok(project_in(place.project()?, 20)) },
    Tool { name: "files", about: "Lists the project's files, one path in each line.", group: Group::Look, changes: false, front: false,
        input: || schema(&[], json!({
            "kind": { "type": "string", "enum": KINDS, "description": "Only files of this kind." },
            "in": { "type": "string", "description": "Only files in this folder, such as library/hero." },
            "all": { "type": "boolean", "description": "Every file, also when there are more than 200." } })),
        example: r#"{"kind":"scene"}"#, args: &["in"],
        shell: &["strobe files", "strobe files --kind scene", "strobe files docs"],
        more: "Hidden files and folders, such as .agents, are not in the list.",
        run: files },
    Tool { name: "look", about: "Shows a scene or clip in short: its layers and keys, or every shape on one frame.", group: Group::Look, changes: false, front: true,
        input: || schema(&["path"], json!({
            "path": { "type": "string", "description": SCENE },
            "frame": { "type": "integer", "minimum": 1, "description": "The shapes on this frame, with their ids, places and colors. Frames count from 1." },
            "all": { "type": "boolean", "description": "Leaves nothing out, however long that gets." } })),
        example: r#"{"path":"scenes/first-bounce.scene.yaml","frame":13}"#, args: &["path"],
        shell: &["strobe look scenes/first-bounce.scene.yaml", "strobe look scenes/first-bounce.scene.yaml --frame 13"],
        more: "Look before you read the whole file. The ids shown are those that strobe change wants. The layer in front comes first.",
        run: look },
    Tool { name: "read", about: "Gives the text of a file, and the stamp that writing it again needs.", group: Group::Look, changes: false, front: false,
        input: || schema(&["path"], json!({ "path": { "type": "string", "description": "The file, from the project's folder." } })),
        example: r#"{"path":"docs/game-design.md"}"#, args: &["path"],
        shell: &["strobe read docs/game-design.md", "strobe read docs/game-design.md --json"],
        more: "The first line is not part of the file: it has the stamp. With --json, text and stamp stand apart.",
        run: |place, input| read(place.project()?, text(&input, "path")) },
    Tool { name: "picture", about: "Draws one frame, or several in rows with their numbers, as a PNG to look at.", group: Group::Look, changes: false, front: true,
        input: || schema(&["path", "frames"], json!({
            "path": { "type": "string", "description": SCENE },
            "frames": { "type": "string", "description": "Which frames: 13, or 11-16, or 1,5,9. At most 100." },
            "width": { "type": "integer", "minimum": 1, "maximum": 8192, "description": "How wide each frame is. Left out: one frame as wide as the scene, at most 1280, and several 320 each." },
            "out": { "type": "string", "description": "The file to make, ending in .png. Left out, it goes to the system's temporary folder." } })),
        example: r#"{"path":"scenes/first-bounce.scene.yaml","frames":"11-16"}"#, args: &["path", "frames"],
        shell: &["strobe picture scenes/first-bounce.scene.yaml --frames 13", "strobe picture scenes/first-bounce.scene.yaml --frames 11-16 --width 480 --out ../look.png"],
        more: "It answers with the picture's path. Open it: a scene that loads can still look wrong. It needs a graphics card.",
        run: |place, input| {
            let p = place.project()?;
            let (scene, _) = scene(p, text(&input, "path"))?;
            render::picture(p, scene, text(&input, "frames"), number(&input, "width"), input["out"].as_str())
        } },
    Tool { name: "map", about: "Draws a map, with its places and a column of its tile set as colors.", group: Group::Look, changes: false, front: false,
        input: || schema(&["do", "path"], json!({
            "do": { "type": "string", "enum": ["picture"], "description": "picture: draws it as a PNG to look at." },
            "path": { "type": "string", "description": "The map, such as levels/hill.map.yaml." },
            "area": { "type": "string", "description": "Only some cells: the first column and row, then the last ones, such as 2,1,6,4." },
            "show": { "type": "string", "description": "Colors the cells by this column of the tile set, such as walk, or by their heights." },
            "hide": { "type": "array", "items": { "type": "string" }, "description": "Layers to leave out, by their ids." },
            "no-objects": { "type": "boolean", "description": "Leaves out the objects and places." },
            "size": { "type": "integer", "minimum": 1, "maximum": 8192, "description": "How long the longer side is in pixels. Left out: 1200." },
            "out": { "type": "string", "description": "The file to make, ending in .png. Left out, it goes to the system's temporary folder." } })),
        example: r#"{"do":"picture","path":"levels/hill.map.yaml","show":"walk"}"#, args: &["do", "path"],
        shell: &["strobe map picture levels/hill.map.yaml", "strobe map picture levels/hill.map.yaml --show walk --hide things --size 800", "strobe map picture levels/hill.map.yaml --area 2,1,6,4 --out ../hill.png"],
        more: "It shows what a game does not: places with their names, and tiles without a picture as boxes with their first letters. With --show, red is no, yellow is a number and gets stronger with it, and each word has a color of its own.",
        run: |place, input| map::picture(place.project()?, &input) },
    Tool { name: "check", about: "Finds broken scenes, missing files, dead links, wrong settings and misplaced files.", group: Group::Look, changes: false, front: true,
        input: || schema(&[], json!({ "path": { "type": "string", "description": "Only this file. Left out, or a folder: the whole project." } })),
        example: "{}", args: &["path"],
        shell: &["strobe check", "strobe check scenes/first-bounce.scene.yaml", "strobe check --json"],
        more: "One line for each thing: the file, the line if it is known, and what is wrong. When all is well it prints nothing, and the exit code is 0; otherwise it is 1.",
        run: checked },
    Tool { name: "commands", about: "Finds commands, editing commands and settings by words, with an example of each.", group: Group::Look, changes: false, front: true,
        input: || schema(&[], json!({
            "about": { "type": "array", "items": { "type": "string" }, "description": "Words that stand in its name or sentence. Left out: the names of all." },
            "all": { "type": "boolean", "description": "Every one that fits, also when there are more than 15." } })),
        example: r#"{"about":["tween"]}"#, args: &["about"],
        shell: &["strobe commands", "strobe commands tween", "strobe commands --json"],
        more: "Editing commands go into strobe change. With --json, everything is there for a program.",
        run: |_, input| commands(&input) },
    Tool { name: "change", about: "Runs editing commands on a scene or clip, saves it and says what is different.", group: Group::Change, changes: true, front: true,
        input: || schema(&["path", "commands"], json!({
            "path": { "type": "string", "description": SCENE },
            "commands": { "type": "array", "items": { "type": "object" }, "description": "Editing commands as JSON, run in order, such as {\"do\":\"set_frame\",\"frame\":13}." },
            "try": { "type": "boolean", "description": "Only says what would be different, and saves nothing." } })),
        example: r#"{"path":"scenes/first-bounce.scene.yaml","commands":[{"do":"set_frame","frame":13},{"do":"select","ids":["ball"]},{"do":"place","h":40}]}"#, args: &["path", "commands"],
        shell: &[r#"strobe change scenes/first-bounce.scene.yaml '{"do":"set_frame","frame":13}' '{"do":"select","ids":["ball"]}' '{"do":"place","h":40}'"#,
            r##"echo '{"do":"set_background","color":"#dbeafe"}' | strobe change scenes/first-bounce.scene.yaml -"##,
            r#"strobe change scenes/first-bounce.scene.yaml --try '{"do":"set_layer","layer":"layer-2"}' '{"do":"set_frame","frame":24}' '{"do":"delete"}'"#],
        more: "It begins on frame 1 of the layer in front, with nothing selected, each time: frame, layer and selection are not kept between two calls.\nWhen one command fails, nothing is saved. strobe commands lists them, and strobe look shows the ids of layers and shapes.\nWith - they are read from the pipe, one in each line.",
        run: |place, input| beside(place.project()?, &input, |p| change(p, &input, &mut || {})) },
    Tool { name: "write", about: "Writes a text file of the project, new or over the one that was read.", group: Group::Change, changes: true, front: false,
        input: || schema(&["path", "text"], json!({
            "path": { "type": "string", "description": "The file, from the project's folder. Folders are made." },
            "text": { "type": "string", "contentMediaType": TEXT, "description": "The whole new text." },
            "stamp": { "type": "string", "description": "What strobe read gave for this file. Left out, only a new file is written." },
            "try": { "type": "boolean", "description": "Only says what would be different, and writes nothing." } })),
        example: r##"{"path":"docs/hero.md","text":"# Hero\n\nA red ball.\n"}"##, args: &["path", "text"],
        shell: &["strobe write docs/villain.md --text '# Villain'", "echo '# Ground' | strobe write docs/ground.md -", "strobe write docs/copy.md --text-file docs/game-design.md --try"],
        more: "When someone else changed the file after it was read, nothing is written: read it again.\nFor one thing in a scene, strobe change is shorter and safer.",
        run: |place, input| beside(place.project()?, &input, |p| write(p, &input)) },
    Tool { name: "new", about: "Makes a project in a folder, with a first scene and guides for agents.", group: Group::Make, changes: true, front: false,
        input: || schema(&["folder"], json!({ "folder": { "type": "string", "description": "The folder. It is made when it is not there." } })),
        example: r#"{"folder":"../my-film"}"#, args: &["folder"],
        shell: &["strobe new ../my-game"],
        more: "What is in the folder already stays as it is.",
        run: |_, input| {
            let folder = text(&input, "folder");
            std::fs::create_dir_all(folder).map_err(|e| format!("{folder} could not be made: {e}"))?;
            let p = crate::told(Project::create(folder)?);
            Ok(Answer::new(format!("{} is ready. Start with docs/game-design.md; agents start with AGENTS.md.", p.root().display()), json!({ "folder": p.root(), "name": p.name() })))
        } },
    Tool { name: "add", about: "Adds an empty scene or document to the project, as New does in the window.", group: Group::Make, changes: true, front: false,
        input: || schema(&["kind", "name"], json!({
            "kind": { "type": "string", "enum": ["scene", "doc"], "description": "What to add." },
            "name": { "type": "string", "description": "What people call it, such as \"Hill at night\". The file's name is made of it." } })),
        example: r#"{"kind":"scene","name":"Hill at night"}"#, args: &["kind", "name"],
        shell: &["strobe add scene 'Hill at dawn'", "strobe add doc Characters"],
        more: "Size, speed and length of a new scene are the settings scene.size, scene.speed and scene.length.",
        run: |place, input| add(place.project()?, text(&input, "kind"), text(&input, "name")) },
    Tool { name: "import", about: "Makes a new project from a Flash film (.swf).", group: Group::Make, changes: true, front: false,
        input: || schema(&["file", "folder"], json!({
            "file": { "type": "string", "description": "The .swf file." },
            "folder": { "type": "string", "description": "The folder of the new project. It has to be new or empty." },
            "from": { "type": "integer", "minimum": 1, "description": "The first frame to take. Left out: the first there is." },
            "to": { "type": "integer", "minimum": 1, "description": "The last frame to take. Left out: the last there is." } })),
        example: r#"{"file":"../film.swf","folder":"../from-flash"}"#, args: &["file", "folder"],
        shell: &["strobe import ../film.swf ../film-1", "strobe import ../film.swf ../film-2 --from 2 --to 4"],
        more: "For a game, with every symbol as a clip, use strobe import-swf --game.",
        run: |_, input| { let folder = text(&input, "folder"); let says = flash::import(text(&input, "file"), folder, number(&input, "from"), number(&input, "to"))?; Ok(Answer::new(says.clone(), json!({ "folder": folder, "text": says }))) } },
    Tool { name: "export", about: "Makes a video of a scene, or a picture of one frame, to keep or publish.", group: Group::Make, changes: true, front: false,
        input: || schema(&["path", "out"], json!({
            "path": { "type": "string", "description": SCENE },
            "out": { "type": "string", "description": "The file to make: .mp4 for a video, .png for a picture of the frame in from." },
            "from": { "type": "integer", "minimum": 1, "description": "The first frame. Left out: 1." },
            "to": { "type": "integer", "minimum": 1, "description": "The last frame. Left out: the scene's last." },
            "width": { "type": "integer", "minimum": 1, "maximum": 8192, "description": "How wide it is. Left out: the setting export.width." },
            "wait": { "type": "boolean", "description": "With false it answers at once, works on by itself, and tells in <out>.log how far it is. Left out: true." } })),
        example: r#"{"path":"scenes/first-bounce.scene.yaml","out":"../film.png","from":13,"width":320}"#, args: &["path", "out"],
        shell: &["strobe export scenes/first-bounce.scene.yaml ../film.mp4 --width 320", "strobe export scenes/first-bounce.scene.yaml ../part.mp4 --from 10 --to 20 --width 320 --wait false"],
        more: "A video needs FFmpeg, and both need a graphics card. The last line of the .log is \"done\" at the end, or what went wrong.",
        run: |place, input| { let p = place.project()?; let path = text(&input, "path"); scene(p, path)?; render::export_scene(p, path, &input) } },
    Tool { name: "saves", about: "Lists what games have saved in the window's Play tab, or forgets it.", group: Group::Play, changes: true, front: false,
        input: || schema(&[], json!({
            "name": { "type": "string", "description": "Only this one, by the name that the game's code gave it. Left out: all." },
            "forget": { "type": "boolean", "description": "Takes it away." },
            "try": { "type": "boolean", "description": "With forget: only says what would go, and takes nothing away." } })),
        example: "{}", args: &["name"],
        shell: &["strobe saves", "strobe saves --forget --try", "strobe saves --forget"],
        more: "strobe saves --forget progress takes only that one away. A game that is running goes on, and finds nothing the next time it asks.\nstrobe play and strobe test neither read nor change these: there, each game begins with nothing saved.",
        run: |place, input| saves::run(place.project()?, &input) },
    Tool { name: "history", about: "Shows what changed in the project's files, and puts back the version before.", group: Group::Change, changes: true, front: false,
        input: || schema(&[], json!({
            "do": { "type": "string", "enum": history::WAYS, "description": "What to do. Left out: steps." },
            "path": { "type": "string", "description": "With steps: only those of this file." },
            "step": { "type": "string", "description": "For show and back: the step, such as 7k2, as steps gives it." },
            "paths": { "type": "array", "items": { "type": "string" }, "description": "For show and back: only these files of the step." },
            "folder": { "type": "string", "description": "For back, in the place of a step: the folder of a project that is gone." },
            "into": { "type": "string", "description": "With folder: puts the project into this folder, which has to be new or empty." },
            "all": { "type": "boolean", "description": "Leaves nothing out, however long that gets." },
            "try": { "type": "boolean", "description": "With back: only says which files would change, and writes nothing." } })),
        example: r#"{"do":"steps"}"#, args: &["do"],
        shell: &["strobe history", "strobe history scenes/first-bounce.scene.yaml", "strobe history lost"],
        more: history::MORE,
        run: |place, input| history::run(place, &input) },
    Tool { name: "notes", about: "Lists the person's notes on words, frames and areas, and answers them.", group: Group::Change, changes: true, front: true,
        input: || schema(&[], json!({
            "do": { "type": "string", "enum": notes::WAYS, "description": "What to do. Left out: list." },
            "id": { "type": "string", "description": "For show, answer and done: the note, such as 7k2q, as list gives it." },
            "path": { "type": "string", "description": "With list: only the notes on this file. With add: the file, or the id of a note to go on with." },
            "text": { "type": "string", "contentMediaType": TEXT, "description": "For answer: what you did, in one or two sentences. For add: what should be different." },
            "as": { "type": "string", "description": "Who says it. Left out: agent with answer, and you with add." },
            "state": { "type": "string", "enum": notes::STATES, "description": "With list: which ones. Left out: open." },
            "words": { "type": "string", "description": "With add: the words in the file that it is about, just as they stand there." },
            "line": { "type": "integer", "minimum": 1, "description": "With words that are there more than once: the line they are nearest to." },
            "frame": { "type": "integer", "minimum": 1, "description": "With add: the frame that it is about, or the first of them." },
            "to": { "type": "integer", "minimum": 1, "description": "With frame: the last frame." },
            "layer": { "type": "string", "description": "With frame: only this layer, by its id or name." },
            "area": { "type": "string", "description": "With frame: a part of the picture as x, y, width and height, such as 420,510,180,90." },
            "shot": { "type": "string", "description": "With add: the id of a shot on a board." },
            "cells": { "type": "string", "description": "With add: cells of a map as column, row, width and height, such as 10,4,20,12." },
            "all": { "type": "boolean", "description": "With list: leaves none out, also when there are more than 20." } })),
        example: r#"{"do":"add","path":"scenes/first-bounce.scene.yaml","frame":13,"text":"The sun is too big."}"#, args: &["do"],
        shell: &["strobe notes", "strobe notes add scenes/first-bounce.scene.yaml --frame 13 'The sun is too big.'", "strobe notes add docs/game-design.md --words 'squashes flat' 'Flatter.'", "strobe notes scenes/first-bounce.scene.yaml"],
        more: notes::MORE,
        run: |place, input| notes::run(place, &input) },
    Tool { name: "settings", about: "Lists, reads, changes and checks the settings, yours and the project's.", group: Group::SetUp, changes: true, front: false,
        input: || schema(&[], json!({
            "do": { "type": "string", "enum": settings::WAYS, "description": "What to do. Left out: show what is not the default." },
            "name": { "type": "string", "description": "The setting, such as drawing.width. For example: the file preferences, layouts, shortcuts, models, keys or project." },
            "value": { "description": "The new value. For rename: the new name." },
            "here": { "type": "boolean", "description": "Sets or unsets it for this project, and not for you everywhere." },
            "about": { "type": "string", "description": "With list: only those with these words in the name or explanation." } })),
        example: r#"{"do":"get","name":"drawing.width"}"#, args: &["do", "name", "value"],
        shell: &["strobe settings", "strobe settings list drawing", "strobe settings set drawing.width 6 --here"],
        more: settings::MORE,
        run: |place, input| {
            let done = settings::run(place.project.as_ref(), &input)?;
            if matches!(input["do"].as_str(), Some("set" | "unset" | "rename")) { window::look_at_settings(); }
            Ok(done)
        } },
    Tool { name: "guides", about: "Says which guides for agents a project lacks, and puts them in.", group: Group::Agents, changes: true, front: false,
        input: || schema(&[], json!({ "add": { "type": "boolean", "description": "Puts in what is missing. Left out: only says it." } })),
        example: "{}", args: &[],
        shell: &["strobe guides", "strobe guides --add"],
        more: "For projects made before some guides were there. A guide that is there is never written over. Only AGENTS.md gets a paragraph about the tests, when it does not name strobe test.",
        run: |place, input| guided(place.project()?, yes(&input, "add")) },
    Tool { name: "window", about: "Shows and steers the window that is open: files, frame, selection, playing, menus.", group: Group::Agents, changes: true, front: false,
        input: window::input, example: r#"{"do":"open","path":"scenes/first-bounce.scene.yaml"}"#, args: &["do"],
        shell: &["strobe window", "strobe window open scenes/first-bounce.scene.yaml", "strobe window frame 13", "strobe window picture --of window --out ../window.png"],
        more: window::MORE,
        run: |place, input| window::run(place.project.as_ref(), &input) },
    Tool { name: "skill", about: "Tells the agents on this computer about Strobe, with a skill in their folders.", group: Group::Agents, changes: true, front: false,
        input: || schema(&[], json!({
            "do": { "type": "string", "enum": skill::WAYS, "description": "What to do. Left out: print the skill." },
            "agent": { "type": "array", "items": { "type": "string" }, "description": "With install or remove: only for these agents, by their names." },
            "force": { "type": "boolean", "description": "With install: also over one that somebody changed." } })),
        example: r#"{"do":"list"}"#, args: &["do"],
        shell: &["strobe skill", "strobe skill install --agent codex --agent hermes", "strobe skill list", "strobe skill remove --agent codex"],
        more: skill::MORE,
        run: |_, input| skill::run(&input) },
    Tool { name: "prime", about: "Prints what an agent should know at the start of a talk about this project.", group: Group::Agents, changes: false, front: false,
        input: || schema(&[], json!({
            "no-skill": { "type": "boolean", "description": "Leaves out the skill, for an agent that has it." },
            "setup": { "type": "boolean", "description": "Only shows the lines that make an agent run this at the start of each talk." } })),
        example: r#"{"no-skill":true}"#, args: &[],
        shell: &["strobe prime", "strobe prime --no-skill", "strobe prime --setup"],
        more: prime::MORE,
        run: |place, input| Ok(prime::run(place, &input)) },
    Tool { name: "doctor", about: "Says what is there and what is not, for when something does not work.", group: Group::SetUp, changes: false, front: false,
        input: || schema(&[], json!({ "fail": { "type": "boolean", "description": "Makes the exit code 1 when something is wrong." } })),
        example: "{}", args: &[],
        shell: &["strobe doctor", "strobe doctor --json"],
        more: doctor::MORE,
        run: |place, input| Ok(doctor::run(doctor::Around::here(place.project.clone())?, yes(&input, "fail"))) },
];

/// Changes a file while the window may have it open: it saves before, and looks after.
pub(crate) fn beside(p: &Project, input: &Value, work: impl FnOnce(&Project) -> Result<Answer, Wrong>) -> Result<Answer, Wrong> {
    if yes(input, "try") { return work(p) }
    window::save(p);
    let done = work(p);
    window::look(p);
    done
}

pub fn find(name: &str) -> Option<&'static Tool> { TOOLS.iter().find(|t| t.name == name) }

/// Does one of them, after making sure that the input is right.
pub fn call(place: &Place, name: &str, input: Value) -> Result<Answer, Wrong> {
    let tool = find(name).ok_or_else(|| Wrong::new("unknown-command", format!("There is no command \"{name}\".{}", hint(name, TOOLS.iter().map(|t| t.name))), Some("\"strobe commands\" lists all.".into())))?;
    run(tool, place, fit(tool, input)?)
}

/// Whether it leaves every file as it is: the history is not brought up to date, and an old strobe.json is not changed over.
pub(crate) fn only_looks(tool: &Tool) -> bool { tool.name == "doctor" }

/// Opens the project that a path is in, for this tool.
pub(crate) fn around(tool: &Tool, path: &std::path::Path) -> Result<Project, String> { if only_looks(tool) { Project::seen(path) } else { Project::around(path).map(crate::told) } }

/// Runs one whose input is right. What others changed before is kept first, and then what it changed itself.
pub(crate) fn run(tool: &Tool, place: &Place, input: Value) -> Result<Answer, Wrong> {
    let seen = place.project.as_ref().filter(|_| !only_looks(tool)).and_then(history::looked);
    let done = (tool.run)(place, input);
    if tool.changes && let Some(mut h) = seen { history::look_again(&mut h); }
    done
}

// --- The input ---------------------------------------------------------------------------

/// "path, frame and all"
pub fn listed<S: AsRef<str>>(all: &[S]) -> String {
    match all { [] => "nothing".into(), [one] => one.as_ref().into(), [first @ .., last] => format!("{} and {}", first.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(", "), last.as_ref()) }
}

/// What a field takes, to go on from "It takes".
pub fn takes(field: &Value) -> String {
    let n = |k: &str| field[k].as_u64();
    if let Some(of) = field["enum"].as_array() { return format!("one of {}", of.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")) }
    match field["type"].as_str() {
        Some("integer") => match (n("minimum"), n("maximum")) { (Some(a), Some(b)) => format!("a whole number from {a} to {b}"), (Some(a), None) => format!("a whole number from {a}"), _ => "a whole number".into() },
        Some("number") => "a number".into(),
        Some("boolean") => "true or false".into(),
        Some("array") => if field["items"]["type"] == "object" { "a list of JSON objects".into() } else { "a list of words".into() },
        Some("object") => "a JSON object".into(),
        Some(_) => "text".into(),
        None => "any value".into(),
    }
}

/// The input as the tool wants it. A number written as text, or one thing where a list belongs, is understood.
pub(crate) fn fit(tool: &Tool, input: Value) -> Result<Value, Wrong> {
    let schema = (tool.input)();
    let empty = Map::new();
    let fields = schema["properties"].as_object().unwrap_or(&empty);
    let example = || Some(format!("An example: {}", tool.example));
    let input = match input { Value::Null => Map::new(), Value::Object(o) => o, v => return Err(Wrong::new("wrong-value", format!("{} takes an object, not {v}.", tool.name), example())) };
    let mut out = Map::new();
    for (name, value) in input {
        let names: Vec<&String> = fields.keys().collect();
        let Some(field) = fields.get(&name) else { return Err(Wrong::new("unknown-field", format!("{} does not know \"{name}\".{}", tool.name, hint(&name, names.iter().map(|n| n.as_str()))), Some(format!("It takes {}.", listed(&names))))) };
        if value.is_null() { continue }
        let value = one(field, value).map_err(|v| Wrong::new("wrong-value", format!("{name} is {v}."), Some(format!("It takes {}.", takes(field)))))?;
        out.insert(name, value);
    }
    for need in schema["required"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        if !out.contains_key(need) { return Err(Wrong::new("missing-field", format!("{} needs {need}: {}", tool.name, fields[need]["description"].as_str().unwrap_or_default()), example())) }
    }
    Ok(out.into())
}

/// A value for one field, or the value again when it cannot be one.
fn one(field: &Value, v: Value) -> Result<Value, Value> {
    if let Some(of) = field["enum"].as_array() { return if of.contains(&v) { Ok(v) } else { Err(v) } }
    match (field["type"].as_str(), v) {
        (Some("string"), v @ Value::String(_)) => Ok(v),
        (Some("string"), Value::Number(n)) => Ok(n.to_string().into()),
        (Some("integer"), v) => {
            let n = match &v { Value::String(s) => s.trim().parse().ok(), v => v.as_f64().filter(|n| n.fract() == 0.0 && *n >= 0.0).map(|n| n as u64) };
            n.filter(|n| *n >= field["minimum"].as_u64().unwrap_or(0) && *n <= field["maximum"].as_u64().unwrap_or(u64::from(u32::MAX))).map(Value::from).ok_or(v)
        }
        (Some("number"), v) => match &v { Value::Number(_) => Ok(v), Value::String(s) => s.trim().parse::<f64>().ok().filter(|n| n.is_finite()).map(Value::from).ok_or(v), _ => Err(v) },
        (Some("boolean"), v) => match &v { Value::Bool(_) => Ok(v), Value::String(s) if s == "true" => Ok(true.into()), Value::String(s) if s == "false" => Ok(false.into()), _ => Err(v) },
        (Some("array"), Value::Array(all)) => all.into_iter().map(|v| one(&field["items"], v)).collect::<Result<Vec<_>, _>>().map(Value::from),
        (Some("array"), v) => one(&field["items"], v).map(|v| vec![v].into()),
        // What is in it is looked at by whoever gets it, who can also say which one it is.
        (Some("object"), v @ (Value::Object(_) | Value::String(_))) => Ok(v),
        (None, v) => Ok(v),
        (_, v) => Err(v),
    }
}

fn text<'a>(input: &'a Value, name: &str) -> &'a str { input[name].as_str().unwrap_or_default() }
fn number(input: &Value, name: &str) -> Option<u32> { input[name].as_u64().map(|n| n as u32) }
fn yes(input: &Value, name: &str) -> bool { input[name] == true }

// --- Looking -----------------------------------------------------------------------------

/// Makes sure that a file is there. If not: the nearest one, and how to see them all.
pub(crate) fn there(p: &Project, path: &str) -> Result<(), Wrong> {
    let full = p.resolve(path).map_err(|e| Wrong::new("outside", e, Some("Paths begin in the project's folder, such as docs/game-design.md.".into())))?;
    if full.is_dir() { return Err(Wrong::new("no-file", format!("{path} is a folder."), Some(format!("See: strobe files {path}")))) }
    if full.exists() { return Ok(()) }
    let files = p.files();
    let mut near = hint(path, files.iter().map(|f| f.path.as_str()));
    // Often only the folder or the ending is missing.
    if near.is_empty() && let Some(f) = files.iter().find(|f| f.path.rsplit('/').next().is_some_and(|n| n == path || n.split('.').next() == Some(path))) { near = format!(" Did you mean {}?", f.path); }
    Err(Wrong::new("no-file", format!("There is no {path}.{near}"), Some("See: strobe files".into())))
}

pub(crate) fn scene(p: &Project, path: &str) -> Result<(Scene, String), Wrong> {
    there(p, path)?;
    if !matches!(kind(path), "scene" | "clip") { return Err(Wrong::new("not-a-scene", format!("{path} is not a scene or a clip."), Some("See: strobe files --kind scene".into()))) }
    Ok(p.scene(path).map_err(|e| if e.contains(path) { e } else { format!("{path}: {e}") })?)
}

/// The project in short, with at most so many documents and scenes.
pub(crate) fn project_in(p: &Project, most: usize) -> Answer {
    let files = p.files();
    let of = |k: &'static str| files.iter().filter(move |f| f.kind == k);
    let counts: Vec<(&str, usize)> = KINDS.into_iter().map(|k| (k, of(k).count())).filter(|c| c.1 > 0).collect();
    let title = |f: &Entry| p.read(&f.path).ok().and_then(|(t, _)| t.lines().find_map(|l| l.trim_start().strip_prefix("# ").map(|h| h.trim().to_owned())));
    let docs: Vec<(&str, Option<String>)> = of("doc").map(|f| (f.path.as_str(), title(f))).collect();
    let scenes: Vec<(&str, Result<Scene, String>)> = of("scene").map(|f| (f.path.as_str(), p.scene(&f.path).map(|s| s.0))).collect();
    let found = check(p).len();
    let named = |(k, n): &(&str, usize)| match *k { "sound" | "scene" | "clip" | "doc" | "table" | "map" | "image" | "font" | "video" | "model" => many(*n, k), "music" => format!("{n} music"), "tiles" => many(*n, "tile set"), k => format!("{n} {k}") };
    let mut out = format!("{}, in {}\nFiles: {}\n", p.name(), p.root().display(), if counts.is_empty() { "none".into() } else { counts.iter().map(named).collect::<Vec<_>>().join(", ") });
    let mut part = |title: &str, kind: &str, rows: Vec<(&str, String)>| {
        if rows.is_empty() { return }
        out += &format!("{title}:\n");
        let wide = rows.iter().take(most).map(|r| r.0.chars().count()).max().unwrap_or(0);
        for (path, says) in rows.iter().take(most) { out += format!("  {path:wide$}   {says}").trim_end(); out.push('\n'); }
        if rows.len() > most { out += &format!("  {most} of {}. All: strobe files --kind {kind}\n", rows.len()); }
    };
    part("Documents", "doc", docs.iter().map(|(p, t)| (*p, t.clone().unwrap_or_default())).collect());
    part("Scenes", "scene", scenes.iter().map(|(p, s)| (*p, match s { Ok(s) => head(s), Err(_) => "cannot be read, see strobe check".into() })).collect());
    out += &if found == 0 { "Nothing is wrong.".into() } else { format!("{} wrong. See: strobe check", if found == 1 { "1 thing is".into() } else { format!("{} things are", thousands(found)) }) };
    Answer::new(out, json!({ "name": p.name(), "folder": p.root(), "files": counts.iter().map(|(k, n)| (k.to_string(), json!(n))).collect::<Map<_, _>>(),
        "documents": docs.iter().map(|(p, t)| json!({ "path": p, "title": t })).collect::<Vec<_>>(),
        "scenes": scenes.iter().map(|(p, s)| match s { Ok(s) => json!({ "path": p, "name": s.name, "size": s.size, "fps": s.fps, "length": s.length }), Err(e) => json!({ "path": p, "error": e }) }).collect::<Vec<_>>(),
        "found": found }))
}

/// "20 of 214. All: strobe files --all"
fn left_out(shown: usize, total: usize, all: &str) -> String { if shown < total { format!("{} of {}. All: {all}", thousands(shown), thousands(total)) } else { String::new() } }

/// A word for the shell, in quotes when it needs them.
pub(crate) fn quoted(word: &str) -> String { if !word.is_empty() && word.chars().all(|c| c.is_alphanumeric() || "/._-".contains(c)) { word.into() } else { format!("'{}'", word.replace('\'', r"'\''")) } }

fn files(place: &Place, input: Value) -> Result<Answer, Wrong> {
    const MOST: usize = 200;
    let p = place.project()?;
    let (what, folder) = (input["kind"].as_str(), text(&input, "in").trim_end_matches('/'));
    if !folder.is_empty() && !p.resolve(folder).map_err(|e| Wrong::new("outside", e, None))?.is_dir() { return Err(Wrong::new("no-file", format!("There is no folder {folder}."), Some("See: strobe files".into()))) }
    let found: Vec<Entry> = p.files().into_iter().filter(|f| what.is_none_or(|k| k == f.kind) && (folder.is_empty() || f.path.strip_prefix(folder).is_some_and(|r| r.starts_with('/')))).collect();
    let shown = &found[..if yes(&input, "all") { found.len() } else { found.len().min(MOST) }];
    let again = format!("strobe files{}{} --all", if folder.is_empty() { String::new() } else { format!(" {}", quoted(folder)) }, what.map_or(String::new(), |k| format!(" --kind {k}")));
    let mut lines: Vec<String> = shown.iter().map(|f| f.path.clone()).collect();
    if found.is_empty() { lines.push("No such files.".into()); }
    if shown.len() < found.len() { lines.push(left_out(shown.len(), found.len(), &again)); }
    Ok(Answer::new(lines.join("\n"), json!({ "files": shown, "truncated": shown.len() < found.len(), "total": found.len() })))
}

fn look(place: &Place, input: Value) -> Result<Answer, Wrong> {
    let path = text(&input, "path");
    let (scene, _) = scene(place.project()?, path)?;
    let (all, frame) = (yes(&input, "all"), number(&input, "frame"));
    let short = match frame {
        Some(f) if f > scene.length => return Err(Wrong::new("no-frame", format!("There is no frame {f}. The scene has {}.", scene.length), None)),
        Some(f) => short_frame(&scene, f, all),
        None => short_scene(&scene, all),
    };
    let mut text = short.text;
    if short.shown < short.total { text += &format!("Shown are {}", left_out(short.shown, short.total, &format!("strobe look {}{} --all", quoted(path), frame.map_or(String::new(), |f| format!(" --frame {f}"))))); }
    let mut data = short.data;
    (data["path"], data["truncated"], data["total"]) = (path.into(), (short.shown < short.total).into(), short.total.into());
    Ok(Answer::new(text, data))
}

fn read(p: &Project, path: &str) -> Result<Answer, Wrong> {
    there(p, path)?;
    let (text, stamp) = p.read(path).map_err(|e| Wrong::new("not-text", e, None))?;
    Ok(Answer::new(format!("{path}, {}, stamp {stamp}\n{text}", many(text.lines().count(), "line")), json!({ "path": path, "text": text, "stamp": stamp })))
}

fn checked(place: &Place, input: Value) -> Result<Answer, Wrong> {
    let p = place.project()?;
    let mut found = check(p);
    let path = text(&input, "path");
    let one = !path.is_empty() && !p.resolve(path).is_ok_and(|f| f.is_dir());
    if one { there(p, path)?; found.retain(|f| f.path == path); }
    let mut text = if found.is_empty() { "Nothing is wrong.".into() } else { found.iter().map(|f| f.to_string()).collect::<Vec<_>>().join("\n") };
    let mut data = json!({ "ok": found.is_empty(), "found": found });
    if !one && guides::untold(p) { text += &format!("\n{UNTOLD}"); data["note"] = UNTOLD.into(); }
    Ok(Answer { found: !found.is_empty(), ..Answer::new(text, data) })
}

/// A note of strobe check and strobe test. It is no finding.
pub(crate) const UNTOLD: &str = "Agents here are not told about the tests. Run: strobe guides --add";

fn guided(p: &Project, add: bool) -> Result<Answer, Wrong> {
    let g = if add { guides::add(p)? } else { guides::look(p) };
    let mut out: Vec<String> = g.missing.iter().map(|m| if add { format!("{m} is there now.") } else { format!("{m} is missing.") }).collect();
    match &g.rule {
        Some(r) if add => out.push(format!("AGENTS.md has a new paragraph in line {}:\n  {}", r.line, r.text)),
        Some(_) => out.push("AGENTS.md does not say that there are tests.".into()),
        None => {}
    }
    let something = !out.is_empty();
    if !something { out.push("No guide is missing.".into()); }
    out.extend(g.other.iter().map(|o| format!("{} is older or was changed: left as it is.", guides::called(o))));
    if something && !add { out.push("Put in what is missing: strobe guides --add".into()); }
    let mut data = json!(g);
    data["added"] = (add && something).into();
    Ok(Answer::new(out.join("\n"), data))
}

/// The one entry of the window's menus that nobody else can run: it starts a program of the person's.
const BY_HAND: &str = "open-agent";

fn commands(input: &Value) -> Result<Answer, Wrong> {
    const MOST: usize = 15;
    let words: Vec<String> = input["about"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(str::split_whitespace).map(str::to_lowercase).collect();
    let fits = |name: &str, about: &str| { let all = format!("{name} {about}").to_lowercase(); words.iter().all(|w| all.contains(w)) };
    let tools: Vec<&Tool> = TOOLS.iter().filter(|t| fits(t.name, t.about)).collect();
    let others: Vec<&crate::words::Word> = crate::words::WORDS.iter().filter(|w| fits(w.name, w.about)).collect();
    let editing: Vec<(String, &str, &str)> = EXAMPLES.iter().map(|(example, about)| (command_name(example), *about, *example)).filter(|(name, about, _)| !in_the_window(name) && fits(name, about)).collect();
    let settings: Vec<_> = SETTINGS.iter().filter(|s| fits(s.name, s.about)).collect();
    let actions: Vec<&Action> = ACTIONS.iter().filter(|a| fits(&a.id, &a.label)).collect();
    let total = tools.len() + others.len() + editing.len() + settings.len() + actions.len();
    let mut out: Vec<String> = vec![];
    let mut shown = total;
    if words.is_empty() {
        let wide = TOOLS.iter().map(|t| t.name.len()).max().unwrap_or(0);
        out.extend(tools.iter().map(|t| format!("{:wide$}  {}", t.name, t.about)));
        out.push(format!("Only in the shell: {}.", listed(&others.iter().map(|w| w.name).collect::<Vec<_>>())));
        out.push(format!("Editing commands, for strobe change: {}.", listed(&editing.iter().map(|e| e.0.as_str()).collect::<Vec<_>>())));
        let mut parts: Vec<&str> = SETTINGS.iter().map(|s| s.name.split('.').next().unwrap_or(s.name)).collect();
        parts.dedup();
        out.push(format!("Settings: {}.", listed(&parts)));
        out.push(format!("In the window, for strobe window run: {}.", listed(&actions.iter().map(|a| a.id.as_str()).filter(|id| *id != BY_HAND).collect::<Vec<_>>())));
        out.push("More about some of them: strobe commands <words>. The whole of one: strobe help <command>.".into());
    } else {
        for t in &tools {
            let schema = (t.input)();
            let fields = schema["properties"].as_object().into_iter().flatten().map(|(name, f)| format!("\n    {name}: {}", f["description"].as_str().unwrap_or_default())).collect::<String>();
            out.push(format!("{}: {}{fields}\n    Example: strobe do {} '{}'", t.name, t.about, t.name, t.example));
        }
        out.extend(others.iter().map(|w| format!("{}: {}\n    Only in the shell. See: strobe help {}", w.name, w.about, w.name)));
        out.extend(editing.iter().map(|(name, about, example)| format!("{name}, for strobe change: {about}\n    Example: {example}")));
        out.extend(settings.iter().map(|s| format!("{}, a setting: {}\n    It takes {}. See: strobe settings {}", s.name, s.about, s.kind.takes(), match s.name.split_once(".*") { Some((part, _)) => format!("list {part}"), None => format!("get {}", s.name) })));
        out.extend(actions.iter().map(|a| if a.id == BY_HAND { format!("{}, in the window: {}\n    Only the person can do this.", a.id, a.label) } else { format!("{}, in the window: {}\n    See: strobe window run {}{}", a.id, a.label, a.id, elsewhere(&a.outside)) }));
        if out.is_empty() { out.push(format!("Nothing has \"{}\" in its name or sentence. strobe commands lists all.", words.join(" "))); }
        else if total > MOST && !yes(input, "all") {
            out.truncate(MOST);
            shown = MOST;
            out.push(left_out(MOST, total, &format!("strobe commands {} --all", words.iter().map(|w| quoted(w)).collect::<Vec<_>>().join(" "))));
        }
    }
    // A program gets all of it.
    let tool = |t: &&Tool| json!({ "name": t.name, "about": t.about, "input": (t.input)(), "example": t.example, "changes": t.changes });
    Ok(Answer::new(out.join("\n"), json!({ "tools": tools.iter().map(tool).collect::<Vec<_>>(),
        "shell": others.iter().map(|w| json!({ "name": w.name, "about": w.about })).collect::<Vec<_>>(),
        "editing": editing.iter().map(|(name, about, example)| json!({ "do": name, "about": about, "example": example })).collect::<Vec<_>>(),
        "settings": settings.iter().map(|s| json!({ "name": s.name, "about": s.about, "takes": s.kind.takes(), "default": s.usual() })).collect::<Vec<_>>(),
        "window": actions.iter().map(|a| json!({ "id": a.id, "label": a.label, "menu": a.menu, "keys": a.keys, "outside": a.outside })).collect::<Vec<_>>(),
        "truncated": false, "total": total, "shown": shown })))
}

/// What does the same as an entry of the window's menus, to go on in the next line.
fn elsewhere(outside: &str) -> String {
    match outside.split_once(':') {
        Some(("edit", name)) if in_the_window(name) => String::new(),
        Some(("edit", name)) => format!("\n    Without the window: {name}, for strobe change"),
        Some(("tool", name)) => format!("\n    Without the window: strobe {name}"),
        Some(("setting", name)) => format!("\n    Without the window: strobe settings set {name}"),
        _ => String::new(),
    }
}

// --- Changing ----------------------------------------------------------------------------

/// Editing commands that make sense only where a scene stays open.
fn in_the_window(name: &str) -> bool { matches!(name, "pointer" | "undo" | "redo" | "save" | "reload" | "overwrite" | "state") }

/// One editing command, from the JSON it was written in, and that JSON. `open`: it is for the scene in the window.
pub(crate) fn command(v: &Value, open: bool) -> Result<(Value, Command), Wrong> {
    let v: Value = match v { Value::String(s) => serde_json::from_str(s).map_err(|e| Wrong::written(format!("{s} is not JSON: {e}."), "One looks like {\"do\":\"set_frame\",\"frame\":13}, in the shell within '…'."))?, v => v.clone() };
    let name = v["do"].as_str().unwrap_or_default().to_owned();
    let name = name.as_str();
    let Some((example, _)) = EXAMPLES.iter().find(|e| command_name(e.0) == name) else {
        let known: Vec<String> = EXAMPLES.iter().map(|e| command_name(e.0)).filter(|n| !in_the_window(n)).collect();
        return Err(Wrong::new("unknown-command", if name.is_empty() { format!("{v} has no \"do\".") } else { format!("there is no editing command \"{name}\".{}", hint(name, known.iter().map(String::as_str))) }, Some(format!("There are {}.", listed(&known)))))
    };
    if open && name == "pointer" { return Err(Wrong::new("wrong-value", "pointer is what a hand does. select and place do the same with numbers.", None)) }
    if !open && in_the_window(name) {
        return Err(Wrong::new("wrong-value", match name {
            "save" => "save is not needed: strobe change saves by itself.".into(),
            "state" => "state shows nothing here. strobe look does.".into(),
            "pointer" => "pointer is what a hand does in the window. Here, add_shape, select and place do it.".into(),
            _ => format!("{name} makes sense only in the window, where the scene stays open. Here nothing is kept between two calls."),
        }, None))
    }
    let known = serde_json::from_value(v.clone()).map_err(|e| Wrong::written(format!("{name}: {e}."), format!("An example: {example}")))?;
    Ok((v, known))
}

/// Selecting what is not there does nothing in the window. Here it has to be said, or what follows goes wrong.
fn selected(e: &Editor, ids: &[String], path: &str) -> Result<(), Wrong> {
    let Some(id) = ids.iter().find(|id| !e.selected().contains(id)) else { return Ok(()) };
    let at = e.frame();
    let of = |l: &strobe_player::Layer| shapes_at(l, at);
    let Some(layer) = e.scene.layers.iter().find(|l| l.id == e.layer()) else { return Ok(()) };
    let here = of(layer);
    let see = format!("See: strobe look {} --frame {at}", quoted(path));
    if every(&here).any(|s| s.id == *id) { return Err(Wrong::new("unknown-shape", format!("\"{id}\" is inside another shape, and these commands reach only the outer ones."), Some("Change it in the file.".into()))) }
    let (text, hint) = match e.scene.layers.iter().find(|l| of(l).iter().any(|s| s.id == *id)) {
        Some(l) => (format!("there is no shape called \"{id}\" on {}, but on {}.", layer.name, l.name), format!("Go there first: {{\"do\":\"set_layer\",\"layer\":\"{}\"}}", l.id)),
        None if here.is_empty() => (format!("there is no shape called \"{id}\" on frame {at}. Nothing is on {} there.", layer.name), see),
        None => (format!("there is no shape called \"{id}\" on frame {at}. On {} there {} {}.", layer.name, if here.len() == 1 { "is" } else { "are" }, listed(&here.iter().rev().take(10).map(|s| s.id.as_str()).collect::<Vec<_>>())), see),
    };
    Err(Wrong::new("unknown-shape", text, Some(hint)))
}

/// Runs editing commands on a file, and saves when all went well. `saving` is called right before that, for tests.
pub fn change(p: &Project, input: &Value, saving: &mut dyn FnMut()) -> Result<Answer, Wrong> {
    let path = text(input, "path");
    scene(p, path)?;
    let list = input["commands"].as_array().map_or(&[][..], Vec::as_slice);
    // Which one it was, counted from 1.
    let nth = |i: usize| move |w: Wrong| Wrong { message: format!("Command {}: {}", i + 1, w.message), ..w };
    let commands: Vec<Command> = list.iter().enumerate().map(|(i, v)| command(v, false).map(|c| c.1).map_err(nth(i))).collect::<Result<_, _>>()?;
    if commands.is_empty() { return Err(Wrong::new("missing-field", "There are no commands to run.", Some("strobe commands lists them.".into()))) }
    let drawing = Drawing::of(&Settings::open(&Home::here(), Some(p)));
    let tries = yes(input, "try");
    // Someone may write the file while we work. Then all is done once more on what is there now.
    for _ in 0..2 {
        let mut e = Editor::open(p.clone(), path, drawing.clone())?;
        let before = e.scene.clone();
        for (i, c) in commands.iter().enumerate() {
            let ids = match c { Command::Select { ids } => ids.clone(), _ => vec![] };
            if let Command::SetFrame { frame } = c && !(1..=e.scene.length).contains(frame) { return Err(nth(i)(Wrong::new("no-frame", format!("there is no frame {frame}. The scene has {}.", e.scene.length), Some("set_length makes it longer.".into())))) }
            e.run(c.clone()).map_err(|says| nth(i)(Wrong::new("failed", lower(&says), says.contains("no layer").then(|| format!("See: strobe look {}", quoted(path))))))?;
            selected(&e, &ids, path).map_err(nth(i))?;
        }
        if !tries && e.dirty() {
            saving();
            e.run(Command::Save {})?;
            if e.conflict() { continue }
        }
        return Ok(different(path, &difference(&before, &e.scene), !tries && before != e.scene))
    }
    Err(Wrong::new("changed-on-disk", format!("{path} is being changed by someone else right now. Nothing was saved."), Some("Try again in a moment.".into())))
}

/// A sentence that goes on after a colon.
fn lower(says: &str) -> String { let mut c = says.chars(); c.next().map_or(String::new(), |f| f.to_lowercase().chain(c).collect()) }

fn different(path: &str, all: &[Difference], saved: bool) -> Answer {
    const MOST: usize = 20;
    // The last line says what is missing.
    let shown = &all[..if all.len() > MOST { MOST - 1 } else { all.len() }];
    let mut lines: Vec<String> = shown.iter().map(|d| d.says.clone()).collect();
    if all.is_empty() { lines.push("Nothing is different.".into()); }
    if shown.len() < all.len() { lines.push(format!("And {} more differences. See: strobe look {}", thousands(all.len() - shown.len()), quoted(path))); }
    Answer::new(lines.join("\n"), json!({ "path": path, "saved": saved, "differences": shown, "truncated": shown.len() < all.len(), "total": all.len() }))
}

fn write(p: &Project, input: &Value) -> Result<Answer, Wrong> {
    let (path, new, tries) = (text(input, "path"), text(input, "text"), yes(input, "try"));
    let stamp = input["stamp"].as_str().filter(|s| !s.is_empty());
    let full = p.resolve(path).map_err(|e| Wrong::new("outside", e, Some("Paths begin in the project's folder, such as docs/game-design.md.".into())))?;
    if full.is_dir() { return Err(Wrong::new("wrong-value", format!("{path} is a folder."), Some("Give the file a name.".into()))) }
    let now = p.stamp(path)?;
    let again = || Some(format!("Read it again: strobe read {}", quoted(path)));
    let other = || Wrong::new("changed-on-disk", format!("{path} is not as it was read: someone else changed it. Nothing was written."), again());
    let old = match stamp {
        None if !now.is_empty() => return Err(Wrong::new("exists", format!("{path} is there already. Nothing was written."), Some(format!("To write over it, give the stamp that strobe read {} shows.", quoted(path))))),
        Some(s) if s != now => return Err(other()),
        Some(_) => Some(p.read(path).map_err(|e| Wrong::new("not-text", e, None))?.0),
        None => None,
    };
    let mut says = match &old {
        None => format!("{path} is new, {}.", many(new.lines().count(), "line")),
        Some(old) if old == new => format!("{path} says the same as before."),
        Some(old) => { let (from, to) = lines_changed(old, new); if to > from { format!("{path} is different in lines {from} to {to}.") } else { format!("{path} is different in line {from}.") } }
    };
    // It is written all the same, for whoever wants to go on later.
    let problem = if matches!(kind(path), "scene" | "clip") { scene_text::read(path, new).err() } else { None };
    if let Some(e) = &problem { says += &format!("\nBut it does not load: {e}"); }
    let mut stamp = stamp.map(str::to_owned);
    if !tries {
        let done = if old.is_none() { p.add(path, new).and_then(|()| p.stamp(path)) } else { p.write(path, new, stamp.as_deref()) };
        let new = done.map_err(|e| if e == CHANGED { other() } else { e.into() })?;
        says += &format!("\nIts stamp is {new}");
        stamp = Some(new);
    }
    Ok(Answer::new(says, json!({ "path": path, "written": !tries, "stamp": stamp, "problem": problem })))
}

/// The first and the last line of the new text that are not as they were.
fn lines_changed(old: &str, new: &str) -> (usize, usize) {
    // With their ends, so that a missing one at the end of the file counts too.
    let (a, b): (Vec<&str>, Vec<&str>) = (old.split_inclusive('\n').collect(), new.split_inclusive('\n').collect());
    let first = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    let last = a[first..].iter().rev().zip(b[first..].iter().rev()).take_while(|(a, b)| a == b).count();
    (first + 1, (b.len() - last).max(first + 1))
}

fn add(p: &Project, what: &str, name: &str) -> Result<Answer, Wrong> {
    let (name, file) = (name.trim(), slug(name)?);
    let (path, text) = if what == "doc" { (format!("docs/{file}.md"), format!("# {name}\n\n")) } else {
        let path = format!("scenes/{file}.scene.yaml");
        let text = scene_text::write(&path, &new_scene(name, &Settings::open(&Home::here(), Some(p))), &Default::default());
        (path, text)
    };
    p.add(&path, &text).map_err(|e| if e.contains("already exists") { Wrong::new("exists", e, Some("Give it another name.".into())) } else { e.into() })?;
    Ok(Answer::new(format!("{path} is there now."), json!({ "path": path, "kind": what })))
}
