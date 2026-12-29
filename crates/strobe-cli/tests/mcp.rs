//! strobe mcp, as an agent meets it: the real program, and the client of the official crate.
use base64::Engine;
use rmcp::model::{CallToolRequestParams, CallToolResult, ContentBlock, ProtocolVersion};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::TokioChildProcess;
use rmcp::{ClientLifecycleMode, ClientServiceExt};
use serde_json::{Value, json};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use strobe_cli::tools::TOOLS;

mod pretended;
use pretended::Window;

const STROBE: &str = env!("CARGO_BIN_EXE_strobe");
const SCENE: &str = "scenes/first-bounce.scene.yaml";

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() { if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { fs::copy(e.path(), to.join(e.file_name())).unwrap(); } }
}

/// A copy of the example, in a folder with room beside it.
struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Room {
    fn new(name: &str) -> Room {
        let dir = std::env::temp_dir().join(format!("strobe-mcp-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/first-bounce"), &dir.join("film"));
        Room(fs::canonicalize(dir).unwrap())
    }
    fn film(&self) -> PathBuf { self.0.join("film") }
    fn read(&self) -> String { fs::read_to_string(self.film().join(SCENE)).unwrap() }
    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(STROBE);
        c.args(args).current_dir(self.film()).env("HOME", &self.0).env("STROBE_CONFIG", self.0.join("config")).env("STROBE_STATE", self.0.join("state")).env("TMPDIR", &self.0).env_remove("CLAUDE_CONFIG_DIR").env_remove("CODEX_HOME");
        c
    }
    async fn agent(&self) -> Agent { agent(self.command(&["mcp"]), false).await }
}

struct Agent(RunningService<RoleClient, ()>);
async fn agent(command: Command, discover: bool) -> Agent {
    let mode = if discover { ClientLifecycleMode::Discover { preferred_versions: vec![ProtocolVersion::V_2026_07_28] } } else { ClientLifecycleMode::Initialize };
    Agent(().serve_with_lifecycle(TokioChildProcess::new(tokio::process::Command::from(command)).unwrap(), mode).await.unwrap())
}
impl Agent {
    async fn call(&self, tool: &str, input: Value) -> CallToolResult {
        let mut asked = CallToolRequestParams::new(tool.to_owned());
        asked.arguments = input.as_object().cloned();
        self.0.call_tool(asked).await.unwrap_or_else(|e| panic!("{tool}: {e}"))
    }
    #[track_caller]
    fn text(r: &CallToolResult) -> String { r.content.iter().filter_map(|c| if let ContentBlock::Text(t) = c { Some(t.text.clone()) } else { None }).collect() }
    async fn says(&self, tool: &str, input: Value) -> String { let r = self.call(tool, input).await; let t = Self::text(&r); assert_ne!(r.is_error, Some(true), "{tool}: {t}"); t }
    async fn wrong(&self, tool: &str, input: Value) -> Value { let r = self.call(tool, input).await; let t = Self::text(&r); assert_eq!(r.is_error, Some(true), "{tool}: {t}"); serde_json::from_str(&t).unwrap() }
}

/// Without a graphics card or FFmpeg, what needs them is left out.
fn cannot(says: &str) -> bool { let no = says.contains("graphics card") || says.contains("needs FFmpeg"); if no { eprintln!("skipped: {says}"); } no }

fn pictures(r: &CallToolResult) -> Vec<Vec<u8>> { r.content.iter().filter_map(|c| if let ContentBlock::Image(i) = c { assert_eq!(i.mime_type, "image/png"); Some(base64::engine::general_purpose::STANDARD.decode(&i.data).unwrap()) } else { None }).collect() }
fn size(png: &[u8]) -> (u32, u32) {
    let mut r = png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap();
    let mut pixels = vec![0; r.output_buffer_size().unwrap()];
    r.next_frame(&mut pixels).unwrap();
    (r.info().width, r.info().height)
}

#[tokio::test]
async fn a_few_tools_reach_everything() {
    let r = Room::new("list");
    for discover in [false, true] {
        let a = agent(r.command(&["mcp"]), discover).await;
        let info = a.0.peer_info().unwrap();
        assert!(info.instructions.as_ref().is_some_and(|i| i.contains("strobe_project")));
        let tools = a.0.list_all_tools().await.unwrap();
        let all = serde_json::to_string(&tools).unwrap();
        eprintln!("{} tools, {} letters, discover: {discover}", tools.len(), all.len());
        assert!(tools.len() <= 10);
        for t in &tools {
            let (about, long) = (t.description.as_ref().unwrap(), if t.name == "strobe_do" { 900 } else { 400 });
            assert!(!about.is_empty() && about.chars().count() < long, "{}", t.name);
            assert!(t.input_schema["type"] == "object" && t.input_schema["properties"]["project"].is_object(), "{}", t.name);
            let marks = t.annotations.as_ref();
            if t.name == "strobe_do" { assert!(marks.is_none()); continue }
            let (marks, tool) = (marks.unwrap(), TOOLS.iter().find(|o| format!("strobe_{}", o.name) == t.name).unwrap());
            assert_eq!((marks.read_only_hint, marks.open_world_hint, marks.destructive_hint.is_some()), (Some(!tool.changes), Some(false), tool.changes));
        }
        let run = tools.iter().find(|t| t.name == "strobe_do").unwrap();
        for t in TOOLS {
            let own = tools.iter().any(|o| o.name == format!("strobe_{}", t.name));
            let through = run.input_schema["properties"]["command"]["enum"].as_array().unwrap().contains(&json!(t.name)) && run.description.as_ref().unwrap().contains(t.name);
            assert!(own != through, "{}", t.name);
        }
        assert!(a.0.call_tool(CallToolRequestParams::new("strobe_lok")).await.unwrap_err().to_string().contains("Did you mean strobe_look?"));
    }
}

/// All that the shell can do with notes, and the picture of an area comes along.
#[tokio::test]
async fn notes_are_read_and_answered() {
    let r = Room::new("notes");
    let a = r.agent().await;
    assert_eq!(a.says("strobe_notes", json!({})).await.trim_end(), "No open notes.");
    let made = a.call("strobe_notes", json!({ "do": "add", "path": SCENE, "frame": 13, "area": "420,510,180,90", "text": "Too big." })).await;
    let id = made.structured_content.unwrap()["id"].as_str().unwrap().to_owned();
    assert!(a.says("strobe_notes", json!({})).await.contains(&format!("{id}   {SCENE}, frame 13, area 420, 510, 180, 90")));
    let shown = a.call("strobe_notes", json!({ "do": "show", "id": id })).await;
    let says = Agent::text(&shown);
    assert!(says.contains("you, today ") && says.contains("Too big."), "{says}");
    if !cannot(&says) { assert_eq!(pictures(&shown).len(), 1); }
    a.says("strobe_notes", json!({ "do": "answer", "id": id, "text": "Smaller now.", "as": "Claude" })).await;
    assert!(a.says("strobe_notes", json!({ "state": "answered" })).await.contains("Claude: Smaller now."));
    assert!(a.says("strobe_notes", json!({ "do": "done", "id": id })).await.contains("Normally the person does this."));
    assert_eq!(a.wrong("strobe_notes", json!({ "do": "show", "id": "zzzz" })).await["error"], "unknown-note");
}

#[tokio::test]
async fn it_says_what_the_shell_says() {
    let r = Room::new("same");
    let a = r.agent().await;
    let shell = |args: &[&str]| String::from_utf8(r.command(args).output().unwrap().stdout).unwrap();
    assert_eq!(a.says("strobe_look", json!({ "path": SCENE, "frame": 13 })).await.trim_end(), shell(&["look", SCENE, "--frame", "13"]).trim_end());
    let looked = a.call("strobe_look", json!({ "path": r.film().join(SCENE), "frame": 13 })).await;
    assert_eq!(looked.structured_content.unwrap()["layers"][0]["shapes"][0]["id"], "ball");
    // Short without words, and whole with them.
    let short = a.call("strobe_commands", json!({})).await;
    assert!(short.structured_content.is_none() && Agent::text(&short).lines().count() < 80);
    let export = a.says("strobe_commands", json!({ "about": ["video"] })).await;
    assert!(export.contains("wait: ") && export.contains(r#"Example: strobe_do with {"command":"export","input":{"path":"#), "{export}");
    let tween = a.says("strobe_commands", json!({ "about": ["tween"] })).await;
    assert!(tween.contains("set_tween, for strobe_change:"), "{tween}");
    // More than are told: how to get the rest is a call too.
    fs::create_dir(r.film().join("data")).unwrap();
    for i in 0..230 { fs::write(r.film().join(format!("data/{i}.csv")), "a\n").unwrap(); }
    let files = a.says("strobe_do", json!({ "command": "files", "input": { "in": "data" } })).await;
    assert!(files.ends_with(r#"200 of 230. All: strobe_do with {"command":"files","input":{"in":"data","all":true}}"#), "{files}");
    // What stands in a file is given as it is.
    fs::write(r.film().join("docs/how.md"), "See: strobe check\n").unwrap();
    assert!(a.says("strobe_do", json!({ "command": "read", "input": { "path": "docs/how.md" } })).await.ends_with("See: strobe check\n"));
}

#[tokio::test]
async fn every_other_command_works_with_its_example() {
    let r = Room::new("do");
    let _window = Window::willing(&r.0, &r.film());
    let a = r.agent().await;
    for t in TOOLS.iter().filter(|t| !t.front) {
        // A film from Flash is made in tools.rs. Here it is enough that it comes to look for one.
        let input: Value = serde_json::from_str(t.example).unwrap();
        let reply = a.call("strobe_do", json!({ "command": t.name, "input": input })).await;
        let says = Agent::text(&reply);
        if t.name == "import" { assert!(reply.is_error == Some(true) && says.contains(r.0.to_str().unwrap()) && says.contains("film.swf"), "{says}"); continue }
        if cannot(&says) { continue }
        assert_ne!(reply.is_error, Some(true), "{}: {says}", t.name);
    }
    // Next to the project, wherever the server was started.
    assert!(r.0.join("my-film/.mcp.json").exists() && r.0.join("my-film/opencode.json").exists());
    assert!(r.film().join("docs/hero.md").exists());
    // Some agents are shown only the data.
    let broken = a.call("strobe_do", json!({ "command": "write", "input": { "path": "scenes/b.scene.yaml", "text": "strobe: 1\n" } })).await;
    assert!(broken.structured_content.unwrap()["problem"].is_string());
    // Written as text, and with the project in the wrong place.
    assert!(a.says("strobe_do", json!({ "command": "strobe_files", "input": format!(r#"{{"kind":"scene","project":"{}"}}"#, r.film().display()) })).await.lines().any(|l| l == SCENE));

    let w = a.wrong("strobe_do", json!({ "command": "exprt" })).await;
    assert!(w["error"] == "unknown-command" && w["message"].as_str().unwrap().contains("Did you mean export?"), "{w}");
    let w = a.wrong("strobe_do", json!({ "command": "export", "input": { "path": SCENE } })).await;
    let hint = w["hint"].as_str().unwrap();
    assert!(w["error"] == "missing-field" && hint.contains("out (needed, text)") && hint.contains(r#"strobe_do with {"command":"export","input":{"#), "{w}");
    let w = a.wrong("strobe_do", json!({ "command": "files", "kind": "scene" })).await;
    assert!(w["message"].as_str().unwrap().contains("\"kind\""), "{w}");
}

#[tokio::test]
async fn a_change_is_saved_and_a_wrong_one_is_not() {
    let r = Room::new("change");
    let a = r.agent().await;
    let was = r.read();
    let commands = |id: &str| json!({ "path": SCENE, "commands": [{ "do": "set_frame", "frame": 13 }, { "do": "select", "ids": [id] }, { "do": "place", "h": 40 }] });
    let w = a.wrong("strobe_change", commands("bal")).await;
    assert_eq!((&w["error"], &w["hint"]), (&json!("unknown-shape"), &json!(format!("Call strobe_look with {{\"path\":\"{SCENE}\",\"frame\":13}}"))));
    let w = a.wrong("strobe_change", json!({ "path": SCENE, "commands": [], "dry": true })).await;
    assert!(w["error"] == "unknown-field" && w["message"].as_str().unwrap().contains("\"dry\""), "{w}");
    assert_eq!(r.read(), was);
    let done = a.call("strobe_change", commands("ball")).await;
    assert_eq!(done.structured_content.as_ref().unwrap()["saved"], true);
    assert!(Agent::text(&done).contains("ball is 40 high (was 96)") && r.read().contains("w: 148, h: 40"));
}

#[tokio::test]
async fn a_picture_can_be_seen() {
    let r = Room::new("picture");
    let a = r.agent().await;
    let one = a.call("strobe_picture", json!({ "path": SCENE, "frames": "13", "width": 640 })).await;
    if cannot(&Agent::text(&one)) { return }
    let png = pictures(&one);
    assert_eq!((png.len(), size(&png[0])), (1, (640, 360)));
    let large = a.call("strobe_picture", json!({ "path": SCENE, "frames": "11-16", "width": 1200, "out": "../large.png" })).await;
    let small = pictures(&large);
    let ((w, h), (whole, _)) = (size(&small[0]), size(&fs::read(r.0.join("large.png")).unwrap()));
    assert!(w == 1568 && h < w && whole > 3600, "{w} by {h}, {whole}");
    if let Some(keep) = std::env::var_os("STROBE_KEEP_PICTURES") { for (name, png) in [("mcp-one.png", &png[0]), ("mcp-small.png", &small[0])] { fs::write(Path::new(&keep).join(name), png).unwrap(); } }
    let (first, second) = tokio::join!(a.call("strobe_picture", json!({ "path": SCENE, "frames": "13", "width": 200 })), a.call("strobe_picture", json!({ "path": SCENE, "frames": "13", "width": 400 })));
    assert_eq!((size(&pictures(&first)[0]).0, size(&pictures(&second)[0]).0), (200, 400));
}

#[tokio::test]
async fn a_long_export_goes_on_by_itself() {
    let r = Room::new("long");
    fs::write(r.film().join(SCENE), r.read().replace("length: 48", "length: 210")).unwrap();
    let a = r.agent().await;
    let export = |more: Value| { let mut input = json!({ "path": SCENE, "out": "../long.mp4", "width": 64 }); input.as_object_mut().unwrap().extend(more.as_object().unwrap().clone()); json!({ "command": "export", "input": input }) };
    let says = a.says("strobe_do", export(json!({}))).await;
    assert!(says.starts_with("Started: 210 frames into "), "{says}");
    let log = || fs::read_to_string(r.0.join("long.mp4.log")).unwrap();
    let until = Instant::now() + Duration::from_secs(60);
    while log().trim_end().ends_with("frames") { assert!(Instant::now() < until, "{}", log()); tokio::time::sleep(Duration::from_millis(50)).await; }
    if cannot(&log()) { return }
    // One that is short enough is waited for.
    let says = a.says("strobe_do", export(json!({ "from": 11, "to": 20, "out": "../short.mp4" }))).await;
    assert!(says.starts_with("10 frames in "), "{says}");
}

/// Starts the server and talks to it by hand. Gives every line it printed, and how long it took to end.
fn by_hand(mut c: Command, lines: &[Value], answers: usize) -> (Vec<String>, Duration) {
    let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    for l in lines { writeln!(stdin, "{l}").unwrap(); }
    let mut out = BufReader::new(child.stdout.take().unwrap()).lines().map(Result::unwrap);
    let mut said: Vec<String> = out.by_ref().take(answers).collect();
    drop(stdin);
    let began = Instant::now();
    said.extend(out);
    assert!(child.wait().unwrap().success());
    (said, began.elapsed())
}

fn hello() -> [Value; 2] { [json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": { "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } } }), json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })] }

#[test]
fn twenty_calls_at_once_and_then_the_end() {
    let r = Room::new("many");
    let mut lines = hello().to_vec();
    for i in 1..=20 {
        let (tool, input) = match i % 4 {
            0 => ("strobe_picture", json!({ "path": SCENE, "frames": "13", "width": 64 })),
            1 => ("strobe_change", json!({ "path": SCENE, "commands": [{ "do": "add_shape", "shape": { "id": format!("n{i}"), "kind": "rect", "x": i, "y": 0, "w": 5, "h": 5 } }] })),
            2 => ("strobe_check", json!({})),
            _ => ("strobe_do", json!({ "command": "nothing" })),
        };
        lines.push(json!({ "jsonrpc": "2.0", "id": i, "method": "tools/call", "params": { "name": tool, "arguments": input } }));
    }
    let (said, ended) = by_hand(r.command(&["mcp"]), &lines, 21);
    let mut ids: Vec<i64> = said.iter().map(|l| { let v: Value = serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")); assert!(v["result"].is_object(), "{l}"); v["id"].as_i64().unwrap() }).collect();
    ids.sort();
    assert_eq!(ids, (0..=20).collect::<Vec<_>>());
    assert!(ended < Duration::from_secs(1), "{ended:?}");
    // Nobody's change was lost.
    for i in [1, 5, 9, 13, 17] { assert!(r.read().contains(&format!("id: n{i},")), "n{i}"); }
}

#[test]
fn it_starts_quickly() {
    let r = Room::new("quick");
    let took = (0..3).map(|_| { let began = Instant::now(); by_hand(r.command(&["mcp"]), &hello(), 1); began.elapsed() }).min().unwrap();
    eprintln!("started, answered and ended in {took:?}");
    assert!(took < Duration::from_millis(100), "{took:?}");
}

#[tokio::test]
async fn it_starts_without_a_project_or_an_environment() {
    let r = Room::new("bare");
    let bare = |args: &[&str]| { let mut c = r.command(args); c.current_dir("/").env_clear().env("HOME", r.0.join("home")).env("PATH", std::env::var_os("PATH").unwrap()); c };
    let a = agent(bare(&["mcp"]), false).await;
    let w = a.wrong("strobe_project", json!({})).await;
    assert_eq!(w, json!({ "error": "no-project", "message": "Which project?", "hint": "Give project, such as /home/me/my-game." }));
    assert_eq!(a.wrong("strobe_do", json!({ "command": "settings", "input": { "do": "set", "name": "drawing.width", "value": 3, "here": true } })).await, w);
    assert!(a.says("strobe_project", json!({ "project": r.film() })).await.starts_with("First bounce, in "));
    assert_eq!(a.wrong("strobe_project", json!({ "project": r.0 })).await["error"], "no-project");
    // It does not guess where a new one should be.
    assert!(a.wrong("strobe_do", json!({ "command": "new", "input": { "folder": "my-film" } })).await["message"].as_str().unwrap().contains("which folder"));
    a.says("strobe_do", json!({ "command": "new", "input": { "folder": r.0.join("new") } })).await;
    assert!(r.0.join("new/strobe.yaml").exists());
    let a = agent(bare(&["mcp", "--project", r.film().to_str().unwrap()]), false).await;
    assert!(a.says("strobe_project", json!({})).await.starts_with("First bounce, in "));
}

#[tokio::test]
async fn settings_are_there_and_keys_are_not_shown() {
    let r = Room::new("settings");
    fs::create_dir(r.0.join("config")).unwrap();
    fs::write(r.0.join("config/keys.yaml"), "example: my-secret-key\n").unwrap();
    let a = r.agent().await;
    let run = |input: Value| a.call("strobe_do", json!({ "command": "settings", "input": input }));
    assert!(Agent::text(&run(json!({ "do": "set", "name": "drawing.width", "value": 6 })).await).starts_with("drawing.width is 6 now: "));
    assert_eq!(Agent::text(&run(json!({ "do": "get", "name": "drawing.width" })).await), "6");
    let mut all = vec![];
    for input in [json!({}), json!({ "do": "list" }), json!({ "do": "check" }), json!({ "do": "files" }), json!({ "do": "get", "name": "keys.example" }), json!({ "do": "example", "name": "keys" })] { all.push(run(input).await); }
    all.push(a.call("strobe_do", json!({ "command": "read", "input": { "path": r.0.join("config/keys.yaml") } })).await);
    all.push(a.call("strobe_commands", json!({ "about": ["key"] })).await);
    for reply in all { assert!(!serde_json::to_string(&reply).unwrap().contains("my-secret-key"), "{reply:?}"); }
}

#[test]
fn the_lines_to_paste_are_right() {
    let r = Room::new("setup");
    let run = |args: &[&str], path: Option<&Path>| { let mut c = r.command(args); if let Some(p) = path { c.env("PATH", p); } c.output().unwrap() };
    let text = |o: std::process::Output| { assert!(o.status.success() && o.stderr.is_empty()); String::from_utf8(o.stdout).unwrap() };
    let away = r.0.join("nothing");
    let here = Path::new(STROBE).parent().unwrap();
    for (path, program) in [(away.as_path(), fs::canonicalize(STROBE).unwrap().to_str().unwrap().to_owned()), (here, "strobe".into())] {
        let all: Vec<Value> = serde_json::from_str(&text(run(&["mcp", "--setup", "--json"], Some(path)))).unwrap();
        assert_eq!(all.iter().map(|a| a["name"].as_str().unwrap()).collect::<Vec<_>>(), ["claude", "codex", "opencode", "hermes"]);
        let whole = text(run(&["mcp", "--setup"], Some(path)));
        for a in &all {
            let (name, command, lines) = (a["name"].as_str().unwrap(), a["command"].as_str().unwrap(), a["lines"].as_str().unwrap());
            assert!(whole.contains(command) && whole.contains(lines) && command.contains(&format!(" {program} ")), "{whole}");
            let one = text(run(&["mcp", "--setup", name], Some(path)));
            assert!(one.contains(lines) && whole.contains(one.trim_end()));
            let v = match name {
                "claude" => serde_json::from_str::<Value>(lines).unwrap()["mcpServers"]["strobe"].clone(),
                "opencode" => { let v = serde_json::from_str::<Value>(lines).unwrap()["mcp"]["servers"]["strobe"].clone(); assert_eq!(v["type"], "local"); json!({ "command": v["command"][0], "args": [v["command"][1]] }) }
                "hermes" => strobe_core::yaml::read(lines).unwrap()["mcp_servers"]["strobe"].clone(),
                _ => { assert_eq!(lines, format!("[mcp_servers.strobe]\ncommand = \"{program}\"\nargs = [\"mcp\"]")); continue }
            };
            assert_eq!(v, json!({ "command": program, "args": ["mcp"] }), "{name}");
        }
    }
    let wrong = run(&["mcp", "--setup", "herms"], None);
    assert!(wrong.status.code() == Some(2) && String::from_utf8_lossy(&wrong.stderr).contains("Did you mean hermes?"));
}

#[tokio::test]
async fn without_a_project_it_takes_the_one_in_the_window() {
    let r = Room::new("window");
    let w = Window::willing(&r.0, &r.film());
    let bare = |at: &Path| { let mut c = Command::new(STROBE); c.arg("mcp").current_dir(at).env_clear().env("HOME", &r.0).env("PATH", std::env::var_os("PATH").unwrap()); c };
    let a = agent(bare(Path::new("/")), false).await;
    assert!(a.says("strobe_project", json!({})).await.starts_with("First bounce, in "));
    assert_eq!(w.asked(), [json!({ "do": "ping" })]);
    assert!(a.says("strobe_do", json!({ "command": "window", "input": { "do": "frame", "frame": 13 } })).await.starts_with("In front: "));
    assert_eq!(w.asked()[1], json!({ "do": "frame", "frame": 13, "in": r.film() }));
    // The folder it stands in comes first.
    copy(&r.film(), &r.0.join("other"));
    let a = agent(bare(&r.0.join("other")), false).await;
    assert!(a.says("strobe_project", json!({})).await.contains("/other"));
    assert!(w.asked().is_empty());
}
