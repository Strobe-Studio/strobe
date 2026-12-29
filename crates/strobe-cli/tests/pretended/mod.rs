//! A window that is none: it writes open.yaml into a home folder of the test, notes what it is asked and says that it is done.
#![allow(dead_code)]
use serde_json::{Value, json};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const TOKEN: &str = "abcdefghijklmnopqrstuvwxyzabcdef";

pub struct Window { asked: Arc<Mutex<Vec<Value>>> }
impl Window {
    /// `says` makes the answer. None: nothing comes back, and the caller waits.
    pub fn new(home: &Path, project: &Path, says: impl Fn(&Value) -> Option<Value> + Send + 'static) -> Window {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let file = strobe_cli::window::file(home);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, format!("port: {}\ntoken: {TOKEN}\npid: 1\nproject: {}\n", listener.local_addr().unwrap().port(), project.display())).unwrap();
        let asked = Arc::new(Mutex::new(vec![]));
        let (noted, project) = (asked.clone(), PathBuf::from(project));
        std::thread::spawn(move || {
            // Who is not answered must not be let go either.
            let mut kept = vec![];
            for stream in listener.incoming().flatten() {
                let mut line = String::new();
                BufReader::new(&stream).read_line(&mut line).unwrap();
                let Ok(mut ask) = serde_json::from_str::<Value>(&line) else { continue };
                assert_eq!(ask.as_object_mut().unwrap().remove("token"), Some(TOKEN.into()));
                let answer = if ask["do"] == "ping" { Some(json!({ "pid": 1, "project": project })) } else { says(&ask) };
                noted.lock().unwrap().push(ask);
                match answer { Some(a) => { let _ = writeln!(&stream, "{a}"); } None => kept.push(stream) }
            }
        });
        Window { asked }
    }

    /// One that does everything.
    pub fn willing(home: &Path, project: &Path) -> Window {
        let state = state(project);
        Window::new(home, project, move |ask| Some(if ask["out"].is_null() { json!({ "state": state }) } else { json!({ "out": ask["out"], "state": state }) }))
    }

    /// What it was asked since the last time.
    pub fn asked(&self) -> Vec<Value> { std::mem::take(&mut *self.asked.lock().unwrap()) }
}

pub fn pointed(project: &Path) -> String { format!("{}: scenes/first-bounce.scene.yaml, frame 13, layer Ball: ball", project.display()) }

pub fn state(project: &Path) -> Value {
    json!({ "project": { "name": "First bounce", "folder": project }, "front": "scenes/first-bounce.scene.yaml", "side": null,
        "sides": [{ "tabs": ["game-design.md", "scenes/first-bounce.scene.yaml"], "front": "scenes/first-bounce.scene.yaml" }],
        "scene": { "path": "scenes/first-bounce.scene.yaml", "frame": 13, "length": 48, "layer": "layer-3", "selected": ["ball"] }, "pointed": pointed(project), "playing": null,
        "layout": { "panel": "right", "width": 256, "show": "both", "share": 0.5, "split": "none", "footer": true, "only": false }, "unsaved": [], "message": null })
}
