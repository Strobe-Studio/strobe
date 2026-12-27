//! Taking the types out, following imports, and saying what is wrong where.
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;
use strobe_code::{Program, Wrong, open, program, strip};
use strobe_core::{Project, check};
use strobe_game::quick::Out;
use swc_common::{FileName, SourceMap, sync::Lrc};
use swc_ecma_ast::EsVersion;
use swc_ecma_parser::{EsSyntax, Syntax, with_file_parser};

const PACKAGES: &str = "Strobe has no packages. Put the code in logic/ and import it from there.";
const MATH: &str = "import { gameMath as Math } from \"strobe\";\n";
const BALL: &str = "import { Clip } from \"strobe\";\nexport default class Ball extends Clip {}\n";

/// A project in a folder that goes away again.
struct Temp(PathBuf);
impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Temp {
    fn new(files: &[(&str, &str)]) -> Temp {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!("strobe-code-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        for (path, text) in files { let p = dir.join(path); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, text).unwrap(); }
        Temp(dir)
    }
    fn project(&self) -> Project { Project::open(self.0.to_str().unwrap()).unwrap() }
}
fn run(files: &[(&str, &str)]) -> Program { program(&Temp::new(files).project()) }
fn names(p: &Program) -> Vec<&str> { p.modules.iter().map(|m| m.name.as_str()).collect() }
fn says(p: &Program) -> Vec<String> { p.wrong.iter().map(|w| format!("{}:{}:{} {}", w.path, w.line, w.column, w.says)).collect() }
fn code<'a>(p: &'a Program, name: &str) -> &'a str { &p.modules.iter().find(|m| m.name == name).unwrap().code }

/// The JavaScript parser, without any TypeScript.
fn is_javascript(text: &str) -> bool {
    let cm: Lrc<SourceMap> = Default::default();
    let (file, mut errors) = (cm.new_source_file(FileName::Anon.into(), text.to_owned()), vec![]);
    with_file_parser(&file, Syntax::Es(EsSyntax::default()), EsVersion::latest(), None, &mut errors, |p| p.parse_module()).is_ok() && errors.is_empty()
}

/// The words of a text with their line and column in UTF-16 units.
fn words(text: &str) -> Vec<(usize, usize, String)> {
    let mut out: Vec<(usize, usize, String)> = vec![];
    for (n, line) in text.lines().enumerate() {
        let (mut column, mut inside) = (1, false);
        for c in line.chars() {
            let is = c.is_alphanumeric() || c == '_';
            if is { if inside { out.last_mut().unwrap().2.push(c); } else { out.push((n + 1, column, c.into())); } }
            inside = is;
            column += c.len_utf16();
        }
    }
    out
}

const TYPED: &str = r#"import { Clip, type Pointer, keys } from "strobe";
import type { Score } from "../logic/score";
type Mood = "calm" | "angry"; const first = 1;
interface Wall { x: number; y?: string } const second = 2;
export default class Ball<T extends object> extends Clip<"Ball"> implements Thing { static last = 3;
  private speed: number = 4; readonly name: string = "Ball";
  declare hidden: string; shown = 5;
  update(dt: number, by?: Score): void { this.x += (this.speed as number) * dt; }
  protected find<K>(key: K, list: Map<K, T[]>): T[] | undefined { return list.get(key)!; }
}
export function near(a: Wall, b: Wall = { x: 1 } satisfies Wall): boolean { return a.x === b.x; }
const later = async (x: number): Promise<number> => x; let maybe: string | null = null;
"#;

#[test]
fn every_word_stays_in_its_place() {
    let out = strip("library/Ball.ts", TYPED).unwrap();
    assert_eq!(out.lines().count(), TYPED.lines().count());
    let was = words(TYPED);
    let is = words(&out);
    for w in &is { assert!(was.contains(w), "{w:?} has moved"); }
    let left: Vec<&str> = is.iter().map(|w| w.2.as_str()).collect();
    for name in ["Clip", "keys", "first", "second", "last", "speed", "shown", "update", "dt", "find", "list", "near", "later", "maybe", "null"] { assert!(left.contains(&name), "{name} is gone"); }
    for name in ["Pointer", "Score", "Mood", "Wall", "private", "readonly", "number", "implements", "hidden", "satisfies", "Promise"] { assert!(!left.contains(&name), "{name} is still there"); }
    assert!(is_javascript(&out) && !is_javascript(TYPED));
    assert_eq!(strip("a.ts", "class A {\n  private speed: number = 4;\n}").unwrap().lines().nth(1), Some("          speed         = 4;"));
}

#[test]
fn what_makes_code_is_refused_with_a_hint() {
    let one = |path: &str, text: &str| { let w = strip(path, text).unwrap_err(); assert_eq!(w.len(), 1, "{w:?}"); assert_eq!(w[0].path, path); (w[0].line, w[0].column, w[0].says.clone()) };
    let is = |line, column, says: &str| (line, column, says.to_owned());
    let union = "`enum` makes code of its own. Use a union of words: `type Mood = \"calm\" | \"angry\"`.";
    assert_eq!(one("a.ts", "let a = 1;\n  enum Mood { calm, angry }"), is(2, 3, union));
    assert_eq!(one("a.ts", "\nconst enum Mood { calm }"), is(2, 1, union));
    assert_eq!(one("a.ts", "class A {\n  constructor(private x: number) {}\n}"), is(2, 23, "Write the field above and set it in the constructor."));
    assert_eq!(one("a.ts", "let a = 1; namespace B { export const c = 1; }"), is(1, 12, "Use a file and `import`."));
    assert_eq!(one("a.ts", "\n\nimport x = require(\"x\");"), is(3, 1, "Use a file and `import`."));
    assert_eq!(one("a.ts", "let b = 1;\nlet a = <any>b;"), is(2, 9, "Write `x as any`."));
    let jsx = "Not known here. Pictures are clips.";
    assert_eq!(one("a.ts", "let a = 1;\nlet b = <div class=\"x\">hi</div>;"), is(2, 9, jsx));
    assert_eq!(one("a.js", "let b = <Ball />;"), is(1, 9, jsx));
    assert_eq!(one("a.tsx", "let a = 1;"), is(1, 1, jsx));
    // Anything else in the parser's words, also in JavaScript.
    for path in ["a.ts", "a.js"] { let (line, _, says) = one(path, "let a = 1;\nlet b = ;"); assert!(line == 2 && !says.is_empty()); }
    // Types in a .js file are a mistake.
    assert_eq!(one("a.js", "let a = 1;\nlet b: number = 2;").0, 2);
    assert_eq!(strip("a.ts", "enum A { a }\nenum B { b }").unwrap_err().len(), 2, "every mistake is told");
    // What declares only types is no code.
    assert!(strip("a.ts", "declare enum A { a }\nnamespace B { export type C = 1 }\ndeclare global { interface Window { a: 1 } }").is_ok());
}

#[test]
fn columns_count_as_editors_do() {
    let text = "/* 😀 äöü */ let größe: Größe<\"😀\"> = 1; let after: string = \"😀\"; let last = 2;\r\nlet next = 3;";
    let out = strip("a.ts", text).unwrap();
    let place = |t: &str, name: &str| words(t).into_iter().find(|w| w.2 == name).unwrap();
    for name in ["größe", "after", "last", "next"] { assert_eq!(place(&out, name), place(text, name)); }
    assert_eq!(out.encode_utf16().count(), text.encode_utf16().count());
    let at = |text: &str| { let w = strip("a.ts", text).unwrap_err(); (w[0].line, w[0].column) };
    // The emoji is two, an umlaut one.
    assert_eq!(at("/*😀ä*/ enum A { a }"), (1, 9));
    assert_eq!(at("let a = 1;\r\n/*😀ä*/ enum A { a }"), (2, 9));
    // Found only after the types are out, which made the line shorter in bytes.
    assert_eq!(at("let a: \"äöü😀\" = 1; class B { accessor x = 1 }"), (1, 40));
    // The mark some editors put in front counts for nothing.
    assert_eq!(at("\u{feff}enum A { a }"), (1, 1));
}

#[test]
fn chance_is_the_game_s_own() {
    let adds = |text: &str| strip("a.ts", text).unwrap().ends_with(MATH);
    assert_eq!(strip("a.ts", "let a = Math.random();").unwrap(), format!("let a = Math.random();\n{MATH}"));
    assert_eq!(strip("a.js", "let a = Math.random(); // end").unwrap(), format!("let a = Math.random(); // end\n{MATH}"));
    for yes in ["f(() => Math.random())", "let a = Math[\"random\"]()", "const { random } = Math;", "function f(Math: any) {} Math.random()", "{ let Math = 1; } Math.random()"] {
        assert!(adds(yes), "{yes}");
        assert!(is_javascript(&strip("a.ts", yes).unwrap()), "{yes}");
    }
    for no in ["// Math.random()\nlet a = \"Math.random()\";", "Math.floor(1)", "let x = { random: 1 }; x.random", "const Math = { random: () => 4 }; Math.random()", "import { gameMath as Math } from \"strobe\"; Math.random()", "{ var Math: any = 1; } Math.random()", "for (var Math of [1]) Math.random()", "const { a: { Math } } = b; Math.random()", "let a: typeof Math.random;"] { assert!(!adds(no), "{no}"); }
}

#[test]
fn imports_lead_to_modules() {
    let p = run(&[
        ("library/Ball.clip.json", "{}"), ("library/ui/Button.clip.json", "{}"), ("scenes/level-1.scene.json", "{}"),
        ("library/Ball.ts", "import { Clip } from \"strobe\"; import { add } from '../logic/score'; let after = 1;\nimport * as ai from \"../logic/ai\"; export * from \"./shared.js\";\nexport default class Ball extends Clip {}"),
        ("library/shared.ts", "export const a: number = 1;"),
        ("library/ui/Button.ts", "import Ball from \"../Ball.ts\";\nexport default class Knopf extends Ball { later() { return import(\"../../logic/late\"); } }"),
        ("scenes/level-1.ts", "import { Scene } from \"strobe\";\nclass Level extends Scene {}\nexport { Level as default };"),
        ("logic/score.ts", "export { b } from \"./plain\"; export function add(n: number) { return n; }"),
        ("logic/plain.js", "export const b = 1;"), ("logic/late.ts", "export {};"), ("logic/ai/index.ts", "import \"../score\"; export {};"),
        // Left out.
        ("logic/types.d.ts", "export type A = 1;"), ("logic/score.test.ts", "enum No {}"), ("logic/.old/a.ts", "enum No {}"), ("library/alone.ts", "enum No {}"),
    ]);
    assert_eq!(says(&p), [""; 0]);
    let mut all = names(&p);
    for m in &p.modules { for n in &m.needs { let at = |n: &str| names(&p).iter().position(|m| *m == n).unwrap(); assert!(at(n) < at(&m.name), "{} comes before {n}", m.name); } }
    all.sort();
    assert_eq!(all, ["library/Ball", "library/shared", "library/ui/Button", "logic/ai/index", "logic/late", "logic/plain", "logic/score", "scenes/level-1"]);
    assert_eq!(code(&p, "library/Ball"), "import { Clip } from \"strobe\"; import { add } from \"strobe:logic/score\"; let after = 1;\nimport * as ai from \"strobe:logic/ai/index\"; export * from \"strobe:library/shared\";\nexport default class Ball extends Clip {}");
    assert!(code(&p, "library/ui/Button").contains("import(\"strobe:logic/late\")"));
    assert!(code(&p, "logic/score").starts_with("export { b } from \"strobe:logic/plain\";"));
    assert_eq!(p.modules.iter().find(|m| m.name == "library/Ball").unwrap().needs, ["logic/score", "logic/ai/index", "library/shared"]);
    let classes: Vec<_> = p.classes.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    assert_eq!(classes, [("library/Ball.clip.json", "library/Ball"), ("library/ui/Button.clip.json", "library/ui/Button"), ("scenes/level-1.scene.json", "scenes/level-1")]);
}

#[test]
fn imports_that_lead_nowhere() {
    let p = run(&[
        ("library/Ball.clip.json", "{}"), ("library/Ball.ts", BALL), ("data/items.json", "{}"), ("logic/ai/index.ts", "export {};"),
        ("library/Hat.clip.json", "{}"),
        ("library/Hat.ts", "import a from \"./Bal\";\nimport b from \"lodash\"; import c from \"../../out\";\nimport d from \"../data/items.json\";\nimport e from \"./nothing-like-it\"; import f from \"../logik/ai\"; import g from \"./ball\";\nexport default class Hat {}"),
        ("logic/a.ts", "enum A {}"), ("logic/b.ts", "import \"/etc/x\";"),
    ]);
    assert_eq!(says(&p), [
        "library/Hat.ts:1:15 ./Bal does not exist. Did you mean ./Ball?".to_owned(), format!("library/Hat.ts:2:15 {PACKAGES}"), "library/Hat.ts:2:39 \"../../out\" is outside the project.".into(),
        "library/Hat.ts:3:15 ../data/items.json is no code. Only .ts and .js files can be imported.".into(),
        "library/Hat.ts:4:15 ./nothing-like-it does not exist.".into(), "library/Hat.ts:4:50 ../logik/ai does not exist. Did you mean ../logic/ai?".into(), "library/Hat.ts:4:79 ./ball does not exist. Did you mean ./Ball?".into(),
        "logic/a.ts:1:1 `enum` makes code of its own. Use a union of words: `type Mood = \"calm\" | \"angry\"`.".into(), "logic/b.ts:1:8 \"/etc/x\" is outside the project.".into(),
    ]);
    assert!(names(&p).contains(&"library/Ball"), "good files are there beside bad ones");
}

#[cfg(unix)]
#[test]
fn a_link_out_of_the_project_is_refused() {
    let (out, t) = (Temp::new(&[("secret.ts", "export {};")]), Temp::new(&[("logic/a.ts", "import \"./secret\";")]));
    std::os::unix::fs::symlink(out.0.join("secret.ts"), t.0.join("logic/secret.ts")).unwrap();
    assert_eq!(says(&program(&t.project())), ["logic/a.ts:1:8 \"./secret\" is outside the project."]);
}

#[test]
fn rings_are_told_unless_they_are_only_types() {
    let clips = [("library/Ball.clip.json", "{}"), ("library/Paddle.clip.json", "{}")];
    let ring = |ball: &str, paddle: &str| run(&[clips[0], clips[1], ("library/Ball.ts", &format!("\n{ball}\nexport default class Ball {{}}")), ("library/Paddle.ts", &format!("{paddle}\nexport default class Paddle {{}}"))]);
    let p = ring("import Paddle from \"./Paddle\";", "import Ball from \"./Ball\";");
    assert_eq!(says(&p), ["library/Ball.ts:2:20 library/Ball and library/Paddle import each other. If it is only for types, write import type."]);
    let p = ring("import type Paddle from \"./Paddle\";", "import Ball from \"./Ball\";");
    assert_eq!((says(&p), names(&p)), (vec![], vec!["library/Ball", "library/Paddle"]));
    let p = run(&[("logic/a.ts", "import \"./b\";"), ("logic/b.ts", "import \"./c\";"), ("logic/c.ts", "import \"./a\";"), ("logic/me.ts", "import \"./me\";")]);
    assert_eq!(says(&p), ["logic/a.ts:1:8 logic/a, logic/b and logic/c import each other. If it is only for types, write import type.", "logic/me.ts:1:8 logic/me imports itself."]);
}

#[test]
fn a_clip_s_file_needs_a_class() {
    let p = run(&[
        ("library/play button.clip.json", "{}"), ("library/play button.ts", "export const a = 1;"), ("library/B.clip.json", "{}"), ("library/B.ts", "let a = 1;\nexport default function f() {}"),
        ("scenes/level-1.scene.json", "{}"), ("scenes/level-1.ts", ""), ("library/C.clip.json", "{}"), ("library/C.ts", "const Other = class {}; export default Other;"),
        ("logic/same.ts", ""), ("logic/same.js", ""),
    ]);
    assert_eq!(says(&p), ["library/B.ts:2:1 needs: export default class B extends Clip", "library/play button.ts:1:1 needs: export default class PlayButton extends Clip", "logic/same.ts:1:1 logic/same.js has the same name. Give one of them another.", "scenes/level-1.ts:1:1 needs: export default class Level1 extends Scene"]);
    assert_eq!(p.classes.into_iter().collect::<Vec<_>>(), [("library/C.clip.json".to_owned(), "library/C".to_owned())]);
}

/// So many files, each of which uses the one before it.
fn many(n: usize) -> Vec<(String, String)> {
    (0..n).map(|i| (format!("logic/part-{i}.ts"), format!("{}{}\nexport const n{i}: number = Math.random();\n", if i > 0 { format!("import {{ n{} }} from \"./part-{}\";\n", i - 1, i - 1) } else { String::new() }, TYPED.replace("../logic/score", "./score").replace("Thing", "Object")))).collect()
}

#[test]
fn many_files_become_javascript_quickly() {
    let files = |n| { let m = many(n); Temp::new(&m.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect::<Vec<_>>()) };
    let p = program(&files(10).project());
    assert_eq!((says(&p), p.modules.len()), (vec![], 10));
    for m in &p.modules { assert!(is_javascript(&m.code), "{}", m.name); }
    let hundred = files(100);
    let project = hundred.project();
    let start = Instant::now();
    let p = program(&project);
    let took = start.elapsed();
    assert_eq!((says(&p), p.modules.len()), (vec![], 100));
    println!("100 files: {took:?}");
    // Only a release build is held to it.
    if !cfg!(debug_assertions) { assert!(took.as_millis() < 100, "{took:?}"); }
}

#[test]
fn check_knows_where_code_belongs() {
    let t = Temp::new(&[]);
    fs::create_dir_all(&t.0).unwrap();
    let p = Project::create(t.0.to_str().unwrap()).unwrap();
    let clip = fs::read_to_string(t.0.join("scenes/scene-1.scene.json")).unwrap();
    for (path, text) in [("library/Ball.clip.json", clip.as_str()), ("library/Ball.ts", BALL), ("scenes/scene-1.ts", ""), ("logic/score.ts", ""), ("logic/ai/walk.js", "")] { p.add(path, text).unwrap(); }
    assert_eq!(check(&p), []);
    for path in ["library/Bal.ts", "scenes/scene-2.ts", "data/rules.ts"] { p.add(path, "").unwrap(); }
    let found: Vec<String> = check(&p).iter().map(|f| f.to_string()).collect();
    assert_eq!(found, ["data/rules.ts: game code belongs in logic/", "library/Bal.ts: belongs to no clip. Code of its own goes in logic/.", "scenes/scene-2.ts: belongs to no scene. Code of its own goes in logic/."]);
}

#[test]
fn a_player_has_no_compiler() {
    for of in ["strobe-player", "strobe-game"] {
        // What ships, with every feature. The tests of strobe-game do use the compiler.
        let out = Command::new(env!("CARGO")).args(["tree", "--offline", "-e", "normal,build", "--all-features", "-p", of]).current_dir(env!("CARGO_MANIFEST_DIR")).output().unwrap();
        let tree = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && tree.contains(of), "{}", String::from_utf8_lossy(&out.stderr));
        assert!(!tree.contains("swc") && !tree.contains("strobe-core"), "{of} has the compiler in it");
    }
}

#[test]
fn mistakes_sort_by_place() {
    let at = |line, column| Wrong { path: "a.ts".into(), line, column, says: String::new() };
    assert!(at(2, 1) < at(10, 1) && at(1, 9) < at(1, 10));
}

#[test]
fn a_project_opens_as_a_game() {
    let t = Temp::new(&[]);
    fs::create_dir_all(&t.0).unwrap();
    let p = Project::create(t.0.to_str().unwrap()).unwrap();
    const SCENE: &str = "scenes/scene-1.scene.json";
    let steps = |p: &Project| open(p, SCENE).map(|mut g| (0..3).flat_map(|_| g.step(Default::default())).collect::<Vec<_>>());
    // Without code it runs the same way.
    assert_eq!(steps(&p), Ok(vec![]));
    let class = |body: &str| format!("import {{ Scene }} from \"strobe\";\nexport default class One extends Scene {{\n{body}\n}}\n");
    p.write("scenes/scene-1.ts", &class("  start() { console.log(\"here\"); }"), None).unwrap();
    let out = steps(&p).unwrap();
    assert!(matches!(&out[..], [Out::Line { at, .. }] if at.says == "here" && at.path == "scenes/scene-1.ts" && at.line == 3), "{out:?}");
    // All mistakes at once, before anything runs.
    p.write("scenes/scene-1.ts", &class("  mood: Mood;\n}\nenum Mood { Calm }\nimport \"./nowhere\";\n{"), None).unwrap();
    assert!(steps(&p).unwrap_err().iter().all(|w| w.path == "scenes/scene-1.ts" && w.line > 3));
    // One that shows only when the file runs, and a scene that is not there.
    p.write("scenes/scene-1.ts", &format!("{}nothing.here;\n", class("")), None).unwrap();
    assert_eq!(steps(&p).unwrap_err(), [Wrong { path: "scenes/scene-1.ts".into(), line: 5, column: 1, says: "nothing is not defined".into() }]);
    p.write("scenes/scene-1.ts", &class(""), None).unwrap();
    assert!(open(&p, "scenes/none.scene.json").is_err_and(|w| w[0].path == "scenes/none.scene.json"));
}
