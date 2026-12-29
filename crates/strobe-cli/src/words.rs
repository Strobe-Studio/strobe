//! The commands that are only in the shell: they are for hands, or have a way of their own to take their options. Their
//! names, sentences, options and examples stand here once, for the help and for everything else that lists them.
use crate::tools::{Answer, Group, Wrong, listed};
use crate::{completions, connect, flash, mcp, play, render, test, to_yaml};

pub struct Word {
    pub name: &'static str,
    pub about: &'static str,
    pub group: Group,
    /// What follows it, as the help shows it.
    pub usage: &'static str,
    pub options: &'static [Opt],
    /// It works in a project's folder, which may be its first word or --project.
    pub folder: bool,
    pub shell: &'static [&'static str],
    pub more: &'static str,
    pub run: Run,
}

/// An option, what it takes (nothing for yes or no), and what it is for.
pub struct Opt(pub &'static str, pub &'static str, pub &'static str);

pub enum Run {
    /// Gives an answer, which --json shows as data.
    Answers(fn(&[String]) -> Result<Answer, Wrong>),
    /// Prints by itself, --json too, and gives the exit code.
    Itself(fn(&[String]) -> i32),
    /// It is part of the shell: do and help.
    Shell,
}

pub const WORDS: &[Word] = &[
    Word { name: "render", about: "Makes a video or a picture of any scene file, as wide as the scene.", group: Group::Make, usage: "<scene> <out.mp4 or out.png>", folder: false,
        options: &[Opt("--from", "number", "The first frame, or the one of a picture. Left out: 1."), Opt("--to", "number", "The last frame. Left out: the scene's last."), Opt("--width", "number", "How wide it is. Left out: as wide as the scene.")],
        shell: &["strobe render scenes/first-bounce.scene.yaml ../frame.png --from 13", "strobe render scenes/first-bounce.scene.yaml ../small.mp4 --width 320"],
        more: "Paths count from where you are. strobe export does the same with paths of the project, and can work on by itself.", run: Run::Answers(rendered) },
    Word { name: "import-swf", about: "Makes a project from a Flash animation or game (.swf).", group: Group::Make, usage: "<file.swf> <new folder>, or --again <project>", folder: false,
        options: &[Opt("--game", "", "Every symbol becomes a clip, to remake a game from."), Opt("--components", "", "With --game: the ready-made parts of Flash come along too."), Opt("--from", "number", "The first frame to take, not with --game."), Opt("--to", "number", "The last frame to take, not with --game."),
            Opt("--as", "folder", "With --game or --again: old scripts in .as files that say which clips are a choice."), Opt("--again", "project", "Follows what you wrote into references/flash/names.csv and choices.csv.")],
        shell: &["strobe import-swf ../film.swf ../my-film", "strobe import-swf ../film.swf ../my-game --game", "strobe import-swf --again ../my-game"],
        more: "The folder has to be new or empty. --as may stand there more than once.", run: Run::Answers(imported_swf) },
    Word { name: "import-fla", about: "Brings in an old .fla: its scripts and keys, and the clips of its .swf.", group: Group::Make, usage: "<old.fla> <new folder>", folder: false,
        options: &[Opt("--swf", "file", "The game made from it, for its clips."), Opt("--components", "", "With --swf: the ready-made parts of Flash come along too."), Opt("--as", "folder", "Old scripts in .as files that say which clips are a choice."), Opt("--again", "project", "The same as with import-swf.")],
        shell: &["strobe import-fla ../old.fla ../old-scripts", "strobe import-fla ../old.fla ../old-game --swf ../film.swf"],
        more: "The .fla has to be from before Flash CS5. Without --swf only the scripts come in: the drawings of a .fla cannot be read.", run: Run::Answers(imported_fla) },
    Word { name: "play", about: "Plays a game by a script, without a screen, and says what failed.", group: Group::Play, usage: "[folder]", folder: true,
        options: &[Opt("--script", "file", "The play script, a .play.yaml file. - reads it from the pipe."), Opt("--all", "", "Every script in tests/."), Opt("--scene", "name", "A scene, without a script."), Opt("--steps", "number", "With --scene: for how many steps. Left out: 600."), Opt("--hold", "keys", "With --scene: keys held down, such as right,a."),
            Opt("--picture", "file", "With --scene: a .png of the end."), Opt("--seed", "number", "Where chance begins. Left out: what the script says, or 1."), Opt("--seconds", "number", "How long one may take. Left out: 60."), Opt("--json", "", "The answer as JSON.")],
        shell: &["strobe play --all", "strobe play --script tests/bounce.play.yaml --json", "strobe play --scene first-bounce --steps 30"],
        more: "Say one of --script, --all and --scene. The exit code is 1 when something failed, and 2 when it could not start.", run: Run::Itself(play::run) },
    Word { name: "test", about: "Checks the project, runs its rule tests (*.test.ts) and plays its scripts.", group: Group::Play, usage: "[folder] [words]", folder: true,
        options: &[Opt("--only", "part", "One of check, rules, play."), Opt("--seed", "number", "Plays only this game of each test with many."), Opt("--games", "number", "How many games each test with many plays, more than its file says."), Opt("--seconds", "number", "How long all of it may take. Left out: 300."), Opt("--json", "", "The answer as JSON.")],
        shell: &["strobe test", "strobe test bounce", "strobe test --only check", "strobe test --games 5000"],
        more: "Words choose tests by a part of their path or name. The exit code is 1 when there is something to mend.", run: Run::Itself(test::run) },
    Word { name: "do", about: "Runs a command with its input as JSON, as MCP does.", group: Group::Agents, usage: "<command> <json>", folder: true, options: &[],
        shell: &[r#"strobe do look '{"path":"scenes/first-bounce.scene.yaml","frame":13}'"#, "echo '{\"kind\":\"doc\"}' | strobe do files -"],
        more: "It takes the commands that \"strobe commands\" lists with an example, not those that are only in the shell. - reads the input from the pipe.", run: Run::Shell },
    Word { name: "to-yaml", about: "Makes the scenes, clips and play scripts of an older project YAML files.", group: Group::SetUp, usage: "[folder]", folder: true,
        options: &[Opt("--try", "", "Only says what would change.")],
        shell: &["strobe to-yaml --try", "strobe to-yaml"],
        more: "Everything that names those files is changed too.", run: Run::Answers(changed_over) },
    Word { name: "mcp", about: "Offers the same commands to agents over MCP, on stdin and stdout.", group: Group::Agents, usage: "[--setup [agent]]", folder: true,
        options: &[Opt("--setup", "", "Only shows the lines that connect an agent: claude, codex, opencode or hermes. Left out: all of them.")],
        shell: &["strobe mcp --setup", "strobe mcp --setup hermes", "strobe mcp --project ."],
        more: "Agents start it by themselves. Without --project it works in the project around the folder it is started in, and each call may name another.\n--setup writes into no file: you paste the lines.", run: Run::Itself(served) },
    Word { name: "completions", about: "Prints a script that completes commands with Tab in your shell.", group: Group::SetUp, usage: "bash, zsh, fish or powershell", folder: false, options: &[],
        shell: &["strobe completions bash", "strobe completions fish"],
        more: completions::MORE, run: Run::Answers(completed) },
    Word { name: "help", about: "Shows all commands, or all about one.", group: Group::SetUp, usage: "[command]", folder: false, options: &[],
        shell: &["strobe help", "strobe help change"],
        more: "strobe change --help and strobe change -h are the same page.", run: Run::Shell },
];

pub fn find(name: &str) -> Option<&'static Word> { WORDS.iter().find(|w| w.name == name) }

/// What was typed after a word: the words without an option, and the options with what they were given.
struct Given { word: &'static Word, plain: Vec<String>, options: Vec<(&'static str, String)> }

impl Given {
    fn read(name: &str, list: &[String]) -> Result<Given, Wrong> {
        let word = find(name).ok_or_else(|| Wrong::from(format!("There is no command {name}.")))?;
        let (mut plain, mut options, mut it) = (vec![], vec![], list.iter());
        while let Some(a) = it.next() {
            if !a.starts_with("--") { plain.push(a.clone()); continue }
            let Some(Opt(name, takes, _)) = word.options.iter().find(|o| o.0 == a) else {
                // Options of the command beside it.
                match (word.name, a.as_str()) {
                    ("import-fla", "--game" | "--from" | "--to" | "--width") => return Err(Wrong::new("unknown-field", "import-fla brings in the whole game. Leave out --game, --from, --to and --width.", None)),
                    ("import-swf", "--swf") => return Err(Wrong::new("unknown-field", "--swf goes with import-fla.", None)),
                    _ => {}
                }
                return Err(unknown(word.name, a, word.options.iter().map(|o| o.0.to_owned()).chain(["--json".into()]).collect()))
            };
            let value = if takes.is_empty() { String::new() } else { it.next().filter(|v| !v.starts_with("--")).cloned().ok_or_else(|| Wrong::new("missing-field", format!("{name} needs {}.", if *takes == "project" { "the folder of a project".into() } else { format!("a {takes}") }), Some(format!("See: strobe help {}", word.name))))? };
            options.push((*name, value));
        }
        Ok(Given { word, plain, options })
    }
    fn has(&self, name: &str) -> bool { self.options.iter().any(|o| o.0 == name) }
    fn get(&self, name: &str) -> Option<&str> { self.options.iter().rev().find(|o| o.0 == name).map(|o| o.1.as_str()) }
    fn number(&self, name: &str) -> Result<Option<u32>, Wrong> { self.get(name).map(|n| n.parse().map_err(|_| self.wrong(&format!("{name} needs a number, not \"{n}\".")))).transpose() }
    fn all(&self, name: &str) -> Vec<String> { self.options.iter().filter(|o| o.0 == name).map(|o| o.1.clone()).collect() }
    fn wrong(&self, says: &str) -> Wrong { Wrong::written(says, format!("See: strobe help {}", self.word.name)) }
    fn usage(&self) -> Wrong { self.wrong(&format!("strobe {} takes {}.", self.word.name, self.word.usage)) }
}

/// "strobe check does not know --foo. It takes --json and --project."
pub fn unknown(command: &str, option: &str, known: Vec<String>) -> Wrong {
    let near = strobe_game::hint(option, known.iter().map(String::as_str));
    Wrong::new("unknown-field", format!("strobe {command} does not know {option}.{near}"), Some(format!("It takes {}.", listed(&known))))
}

fn completed(list: &[String]) -> Result<Answer, Wrong> {
    let g = Given::read("completions", list)?;
    let [shell] = &g.plain[..] else { return Err(g.usage()) };
    completions::script(shell).map(said).ok_or_else(|| Wrong::written(format!("There is no script for {shell}.{}", strobe_game::hint(shell, completions::SHELLS.into_iter())), format!("There are {}.", listed(&completions::SHELLS))))
}

fn rendered(list: &[String]) -> Result<Answer, Wrong> {
    let g = Given::read("render", list)?;
    let [scene, out] = &g.plain[..] else { return Err(g.usage()) };
    Ok(render::render(scene, out, g.number("--from")?.unwrap_or(1), g.number("--to")?, g.number("--width")?)?)
}

/// Follows the lists of a project that was imported before.
fn again(g: &Given) -> Option<Result<Answer, Wrong>> {
    let project = g.get("--again")?;
    // The files were read the first time. What is in the project now is what counts.
    if g.plain.len() > 1 || g.options.iter().any(|o| !matches!(o.0, "--again" | "--as")) { return Some(Err(g.wrong("--again needs only the project: strobe import-swf --again <project>"))) }
    Some(flash::again(project, &g.all("--as")).map(said).map_err(Wrong::from))
}

/// strobe mcp: serves until stdin ends, or shows how to connect an agent.
fn served(list: &[String]) -> i32 {
    let json = list.iter().any(|a| a == "--json");
    let list: Vec<String> = list.iter().filter(|a| *a != "--json").cloned().collect();
    let shown = |w: Wrong| { if json { say!("{}", w.data()); } else { complain!("{w}"); } w.exit() };
    let g = match Given::read("mcp", &list) { Ok(g) => g, Err(w) => return shown(w) };
    match (g.has("--setup"), &g.plain[..]) {
        (false, []) => mcp::serve(None),
        (false, [project]) => mcp::serve(Some(project.clone())),
        (true, names @ ([] | [_])) => match names.first().map_or_else(|| Ok(connect::agents()), |n| connect::agent(n).map(|a| vec![a])) {
            Ok(all) => { if json { say!("{}", serde_json::json!(all)); } else { say!("{}", connect::text(&all)); } 0 }
            Err(w) => shown(w),
        },
        _ => shown(g.usage()),
    }
}

fn said(text: String) -> Answer { Answer { text, ..Answer::default() } }

fn imported_swf(list: &[String]) -> Result<Answer, Wrong> {
    let g = Given::read("import-swf", list)?;
    if let Some(done) = again(&g) { return done }
    let (from, to, scripts) = (g.number("--from")?, g.number("--to")?, g.all("--as"));
    let [file, folder] = &g.plain[..] else { return Err(g.usage()) };
    if g.has("--game") {
        if from.is_some() || to.is_some() { return Err(g.wrong("--game brings in the whole file. Leave out --from and --to.")) }
        return Ok(said(flash::game(file, folder, g.has("--components"), None, &scripts)?))
    }
    if g.has("--components") { return Err(g.wrong("--components goes with --game.")) }
    if !scripts.is_empty() { return Err(g.wrong("--as goes with --game, import-fla and --again.")) }
    Ok(said(flash::import(file, folder, from, to)?))
}

fn imported_fla(list: &[String]) -> Result<Answer, Wrong> {
    let g = Given::read("import-fla", list)?;
    if let Some(done) = again(&g) { return done }
    if g.has("--components") && !g.has("--swf") { return Err(g.wrong("--components goes with --swf.")) }
    let [file, folder] = &g.plain[..] else { return Err(g.usage()) };
    Ok(said(flash::import_fla(file, folder, g.get("--swf"), g.has("--components"), &g.all("--as"))?))
}

fn changed_over(list: &[String]) -> Result<Answer, Wrong> {
    let g = Given::read("to-yaml", list)?;
    match &g.plain[..] { [] => Ok(to_yaml::run(".", g.has("--try"))?), [folder] => Ok(to_yaml::run(folder, g.has("--try"))?), _ => Err(g.usage()) }
}
