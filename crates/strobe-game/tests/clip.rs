//! Clips that code adds, removes, listens to and finds, and scenes that follow each other.
mod common;
use common::*;
use serde_json::json;
use strobe_game::quick::{Game, Kind as Say, Out};
use strobe_game::{Input, Prop};
use strobe_player::format::hex;
use strobe_player::{Action, Kind, Painter, Scene, Shape};

fn number(g: &mut Game, name: &str) -> f64 { get(g, name, Prop::X) }
/// The colours of what is painted, back to front.
fn colors(g: &mut Game) -> Vec<String> {
    let (mut p, mut w) = (Painter::new(), g.world());
    let [x, y] = w.scene().size;
    w.paint(&mut p, x, y);
    p.finish();
    let mut c: Vec<_> = p.mesh.vertices.iter().map(|v| hex(v.color)).collect();
    c.dedup();
    c
}
fn dot(color: &str) -> Scene { with_settings(holding_shape(Shape { fill: Some(color.into()), tie: [("fill".to_owned(), "color".to_owned())].into(), ..Shape::new("dot", Kind::Rect, 0.0, 0.0, 100.0, 100.0) }), json!([{ "name": "color", "type": "color", "value": color }])) }
fn holding_shape(s: Shape) -> Scene { timeline(1, 60.0, &[(1, &[s])]) }
/// Runs one scene's code for some steps and gives what it wrote.
fn wrote(files: &[(&str, Scene)], code: &[(&str, &str)], main: &str, n: usize) -> Vec<String> {
    let main = scene_class(main);
    let mut all = vec![("scenes/main.ts", &*main)];
    all.extend(code);
    lines(&well(&mut game(files, &all), n)).into_iter().map(str::to_owned).collect()
}

#[test]
fn a_rain_of_clips() {
    let main = "import { Scene, game } from \"strobe\";\nimport { count } from \"../logic/count\";\nexport default class Main extends Scene {\n  update() {\n    for (let i = 0; i < 5; i++) this.add(\"Drop\", { x: i * 20, y: 0 });\n    if (game.steps === 1000) console.log(count.started, count.removed, this.all(\"Drop\").length, this.all().length);\n  }\n}\n";
    // The scene's own update runs before those of its drops, so in step 1000 those of step 940 are still there.
    let drop = "import { Clip } from \"strobe\";\nimport { count } from \"../logic/count\";\nexport default class Drop extends Clip {\n  age = 0;\n  start() { count.started++; }\n  update() { this.y++; if (++this.age === 60) this.remove(); }\n  onRemove() { count.removed++; }\n}\n";
    let mut g = game(&[("scenes/main", holding(&[])), ("Drop", plain(1))], &[("logic/count.ts", "export const count = { started: 0, removed: 0 };\n"), ("scenes/main.ts", main), ("library/Drop.ts", drop)]);
    assert_eq!(lines(&well(&mut g, 1000)), ["5000 4695 305 305"]);
    assert_eq!(g.world().children(0).len(), 300);
}

#[test]
fn what_is_added_is_there_at_once() {
    let sign = class("Sign", "  ready = false;\n  start() { this.ready = this.lamp.lit; console.log(\"start\", this.name, this.x, this.label, this.parent === this.scene); }\n  update() { console.log(\"update\"); }");
    let lamp = class("Lamp", "  lit = false;\n  start() { this.lit = true; console.log(\"lamp\"); }");
    let label = json!([{ "name": "label", "type": "text", "value": "Button" }]);
    let files = [("scenes/main", holding(&[])), ("Sign", with_settings(holding(&[on("Lamp")]), label)), ("Lamp", plain(1))];
    let main = r#"  hi: Sign;
  start() {
    const s = this.add("Sign", { x: 0.1, y: 7, w: 50, turn: 90, alpha: 0.5, visible: false, depth: 3, name: "hi", pivot: [0.5, 1], set: { label: "Hi" } });
    console.log(s === this.hi, s.label, s.ready, s.x, s.y, s.w, s.h, s.turn, s.alpha, s.visible, s.depth, s.lamp.lit);
    const t = this.add("Sign", { scale: 2, h: 30 });
    console.log(t.x, t.y, t.w, t.h, t.name, t.depth);
    t.remove();
  }
  update() { console.log("scene"); if (this.hi.frame && !this.more) { this.more = this.add("Lamp"); this.more.update = () => {}; } }"#;
    let main = main.replace("  hi: Sign;", "  hi: any;\n  more: any;");
    assert_eq!(wrote(&files, &[("library/Sign.ts", &sign), ("library/Lamp.ts", &lamp)], &main, 2), [
        "start hi 0.1 Hi true", "lamp", "true Hi false 0.1 7 50 100 90 0.5 false 3 true",
        "start null 0 Button true", "lamp", "0 0 200 30 null null",
        // It was there before the walk of the first step began.
        "scene", "lamp", "update", "scene", "update"]);
}

#[test]
fn one_added_in_update_is_updated_in_the_next_step() {
    let ball = class("Ball", "  start() { console.log(\"start\"); }\n  update() { console.log(\"ball\", this.frame); }");
    let main = "  update() { console.log(\"scene\"); if (!this.done) { this.done = true; this.add(\"Ball\"); console.log(\"added\"); } }";
    assert_eq!(wrote(&[("scenes/main", holding(&[])), ("Ball", ball_of(9))], &[("library/Ball.ts", &ball)], main, 3), ["scene", "start", "added", "scene", "ball 2", "scene", "ball 3"]);
}
fn ball_of(length: u32) -> Scene { plain(length) }

#[test]
fn what_cannot_be_added_says_why() {
    let main = scene_class(r#"  ball2() {}
  update() {
    const all = [
      () => this.add("Bal"),
      () => this.add("ui/Buton"),
      () => this.add("Nothing like it"),
      () => this.add("../library/Ball"),
      () => this.add("Ball", { lable: "Hi" }),
      () => this.add("Ball", { set: { lable: "Hi" } }),
      () => this.add("Ball", { set: { label: 5 } }),
      () => this.add("Ball", { x: "5" }),
      () => this.add("Ball", { x: 0 / 0 }),
      () => this.add("Ball", { name: "ball" }),
      () => this.add("Ball", { name: "ball2" }),
      () => this.add("Ball", { name: "x" }),
      () => this.add(5),
      () => this.remove(),
      () => this.ball.toFront(),
      () => this.on("press", 5),
      () => this.ball.toScene(1),
      () => this.add("Ball", { pivot: 1 }),
    ];
    all[this.n = (this.n ?? -1) + 1]?.();
    if (this.n > 20 && this.all().length !== 1) console.log("too many");
  }"#);
    let ball = with_settings(plain(1), json!([{ "name": "label", "type": "text", "value": "" }]));
    let mut g = game(&[("scenes/main", holding(&[on("Ball")])), ("Ball", ball), ("ui/Button", plain(1))], &[("scenes/main.ts", &main)]);
    let out = steps(&mut g, 25);
    let said = troubles(&out);
    assert_eq!(lines(&out), [""; 0]);
    let says: Vec<&str> = said.iter().map(|s| s.split_once(' ').unwrap().1).collect();
    assert_eq!(says, [
        "There is no clip Bal in library/. Did you mean Ball?",
        "There is no clip ui/Buton in library/. Did you mean ui/Button?",
        "There is no clip Nothing like it in library/.",
        "There is no clip ../library/Ball in library/.",
        "add does not take lable. A setting of the clip goes into set: { lable: … }.",
        "Ball has no setting \"lable\". It has label.",
        "label takes text, not a number.",
        "x takes a number, not \"5\".",
        "x became NaN in scenes/main.ts:14.",
        "The scene has something called ball already. Choose another name.",
        "The scene has something called ball2 already. Choose another name.",
        "The scene has something called x already. Choose another name.",
        "add takes the name of a clip, not 5.",
        "A scene cannot be removed. Use goto to leave a scene.",
        "Only what code has added goes to the front or the back. Set depth for this one.",
        "on(\"press\") takes a function, not 5.",
        "toScene takes two numbers, not undefined.",
        "pivot takes two numbers, such as [0.5, 1] for the middle of the lower edge."]);
    assert!(said[0].starts_with("scenes/main.ts:6:"), "{}", said[0]);
}

#[test]
fn a_name_is_free_again() {
    let main = "  start() { const a = this.add(\"Ball\", { name: \"b\" }); a.remove(); const b = this.add(\"Ball\", { name: \"b\" }); console.log(this.b === b, a !== b, a.name); }";
    assert_eq!(wrote(&[("scenes/main", holding(&[])), ("Ball", plain(1))], &[], main, 1), ["true true b"]);
}

#[test]
fn one_that_the_timeline_placed_stays_away() {
    let ball = class("Ball", "  start() { console.log(\"start\", this.scene.frame); }\n  onRemove() { console.log(\"gone\", this.scene.frame, this.x); }");
    let main = "  update() {\n    if (this.frame === 3) { this.old = this.ball; this.ball.remove(); this.ball?.remove(); this.old.remove(); console.log(this.ball, this.all().length); }\n    if (this.frame === 9) console.log(this.ball !== this.old);\n    if (this.frame === 5) console.log(this.ball);\n  }";
    // The key on frame 4 has it still, that on 6 does not, and 8 brings it back.
    let scene = timeline(20, 60.0, &[(1, &[on("Ball")]), (4, &[named("Ball", "ball", 9.0)]), (6, &[]), (8, &[on("Ball")])]);
    assert_eq!(wrote(&[("scenes/main", scene), ("Ball", plain(1))], &[("library/Ball.ts", &ball)], main, 10),
        ["start 2", "gone 3 50", "undefined 0", "undefined", "start 8", "true"]);
}

#[test]
fn what_was_removed_is_not_painted() {
    let main = scene_class("  update() { if (this.frame === 3) this.a.remove(); if (this.frame === 4) this.add(\"C\", { x: 50, y: 50 }); if (this.frame === 5) this.add(\"A\", { x: 50, y: 50 }).toBack(); }");
    let mut g = game(&[("scenes/main", timeline(9, 60.0, &[(1, &[on("A"), on("B")])])), ("A", dot("#aa0000")), ("B", dot("#00bb00")), ("C", dot("#0000cc"))], &[("scenes/main.ts", &main)]);
    let mut seen = vec![];
    for _ in 0..4 { well(&mut g, 1); seen.push(colors(&mut g)); }
    assert_eq!(seen, [vec!["#aa0000", "#00bb00"], vec!["#00bb00"], vec!["#00bb00", "#0000cc"], vec!["#00bb00", "#aa0000", "#0000cc"]]);
}

#[test]
fn removed_in_the_middle_of_a_step() {
    let ball = class("Ball", "  update() { console.log(\"update\", this.name); if (this.name === \"b\") { this.remove(); console.log(this.name, this.x, this.scene.b); } if (this.name === \"c\") this.scene.d?.remove(); }\n  onRemove() { console.log(\"gone\", this.name); }");
    let boxed = class("Box", "  start() { this.eye.word = \"kept\"; }\n  update() { this.remove(); console.log(\"box\", this.eye); }\n  onRemove() { console.log(\"box gone\"); }");
    let eye = class("Eye", "  update() { console.log(\"never\"); }\n  onRemove() { console.log(\"eye gone\", this.word); }");
    let balls = holding(&[named("Ball", "b", 0.0), named("Ball", "c", 0.0), named("Ball", "d", 0.0), on("Box")]);
    let files = [("scenes/main", balls), ("Ball", plain(1)), ("Box", holding(&[on("Eye")])), ("Eye", plain(1))];
    let mut g = game(&files, &[("library/Ball.ts", &ball), ("library/Box.ts", &boxed), ("library/Eye.ts", &eye)]);
    assert_eq!(lines(&well(&mut g, 1)), ["update b", "gone b", "b 50 undefined", "update c", "gone d", "eye gone kept", "box gone", "box undefined"]);
    assert_eq!(lines(&well(&mut g, 1)), ["update c"]);
}

#[test]
fn listeners_end() {
    let main = r#"  start() {
    const b = this.ball, log = (w: string) => (...a: any[]) => console.log(w, ...a);
    const off = b.on("jump", (n: number) => { log("once")(n); off(); b.on("jump", log("late")); });
    b.on("jump", log("always"));
    const never = b.on("jump", log("never")); never(); never();
    b.on("remove", log("removed"));
    b.on("end", log("ended"));
    this.add("Guest");
    b.tell("jump", 1);
    b.tell("jump", 2);
    b.play("idle", { once: true });
  }
  update() {
    if (this.frame === 4) { this.guest.remove(); this.ball.tell("jump", 3); }
    if (this.frame === 5) { this.ball.remove(); this.ball?.tell("jump", 4); }
  }"#;
    let ball = class("Ball", "  onJump(n: number) { console.log(\"method\", n); }\n  onRemove() { console.log(\"onRemove\"); }");
    let guest = class("Guest", "  start() { this.scene.guest = this; this.scene.ball.on(\"jump\", () => console.log(\"guest\", this.x)); }");
    let files = [("scenes/main", timeline(20, 60.0, &[(1, &[on("Ball")])])), ("Ball", labelled(plain(2), &[(1, "idle")])), ("Guest", plain(1))];
    assert_eq!(wrote(&files, &[("library/Ball.ts", &ball), ("library/Guest.ts", &guest)], main, 6), [
        "method 1", "once 1", "always 1", "guest 0", "method 2", "always 2", "guest 0", "late 2",
        "ended idle", "method 3", "always 3", "late 3", "onRemove", "removed"]);
}

#[test]
fn the_pointer_counts_while_somebody_listens() {
    let main = scene_class("  start() { this.ball.turn = 90; const off = this.ball.on(\"press\", (at: any) => { console.log(\"press\", Math.round(at.x), Math.round(at.y)); off(); }); this.ball.on(\"release\", (at: any) => console.log(\"release\", Math.round(at.x))); }");
    let ball = |name: &str| Shape { w: 50.0, ..named("Ball", name, 25.0) };
    let mut g = game(&[("scenes/main", holding(&[ball("ball")])), ("Ball", plain(1))], &[("scenes/main.ts", &main)]);
    well(&mut g, 1);
    let at = |x: f32, down| { let mut i = mouse(down); i.fingers[0].x = x; i };
    // Its middle is at 50, 50. Turned a quarter, 20 to the right of it is up in its own coordinates.
    let press = |g: &mut Game| { g.step(at(70.0, true)); let out = g.step(at(70.0, false)); assert_eq!(troubles(&out), [""; 0]); lines(&out).iter().map(|s| s.to_string()).collect::<Vec<_>>() };
    assert_eq!(press(&mut g), ["release 50", "press 50 30"]);
    assert_eq!(press(&mut g), ["release 50"]);
    let ball = child(&mut g, "ball");
    g.world().remove(ball).unwrap();
    assert_eq!(press(&mut g), [""; 0]);
}

#[test]
fn all_that_are_inside() {
    let main = r#"import { Scene } from "strobe";
import Ball from "../library/Ball";
export default class Main extends Scene {
  start() {
    const names = (all: any[]) => all.map((c) => c.name).join();
    this.add("Ball", { name: "new" });
    this.b.depth = 2; this.a.depth = 3;
    console.log(names(this.all()), names(this.all("Ball")), names(this.all(Ball)), names(this.box.all("Ball")), this.all("Nobody").length, this.parent);
    this.a.depth = null;
    console.log(names(this.all("Ball")), this.a.depth, this.b.depth);
  }
}
"#;
    let ball = class("Ball", "");
    let red = "import Ball from \"./Ball\";\nexport default class Red extends Ball {}\n";
    let files = [("scenes/main", holding(&[named("Ball", "a", 0.0), on("Box"), named("Ball", "b", 0.0)])), ("Box", holding(&[named("Ball", "c", 0.0), on("Red")])), ("Ball", plain(1)), ("Red", plain(1))];
    let mut g = game(&files, &[("scenes/main.ts", main), ("library/Ball.ts", &ball), ("library/Red.ts", red)]);
    // Those with a depth stand where the first of them was.
    assert_eq!(lines(&well(&mut g, 1)), ["b,a,box,c,red,new b,a,c,new b,a,c,red,new c 0 null", "a,c,b,new null 2"]);
}

#[test]
fn places_through_every_holder() {
    let main = r#"  start() {
    const show = (p: any) => `${p.x.toFixed(2)},${p.y.toFixed(2)}`;
    const { ball, deep } = this.box;
    const p = ball.toScene(100, 50);
    console.log(show(p), show(ball.fromScene(p.x, p.y)), show(deep.toScene(50, 50)), show(this.toScene(3, 4)));
    this.box.x += 10;
    console.log(show(ball.toScene(100, 50)));
    ball.turn = 0;
    console.log(show(ball.toScene(100, 50)));
    const mine = this.box.add("Ball", { x: 0, y: 0 });
    console.log(show(mine.toScene(50, 50)));
    ball.remove();
    console.log(show(ball.toScene(100, 50)));
    this.box.w = 0;
    console.log(show(deep.fromScene(7, 7)));
  }"#;
    // Shown at half its size.
    let group = Shape { view: Some([100.0; 2]), inside: vec![named("Ball", "deep", -10.0)], ..Shape::new("g", Kind::Group, 10.0, 10.0, 50.0, 50.0) };
    let ball = Shape { x: 60.0, y: 0.0, w: 20.0, h: 40.0, rot: 30.0, ..on("Ball") };
    let boxed = Shape { x: 200.0, y: 175.0, w: 200.0, h: 50.0, rot: 90.0, flip: true, ..on("Box") };
    let files = [("scenes/main", holding(&[boxed])), ("Box", holding(&[ball, group])), ("Ball", plain(1))];
    // Of the ball: 50 right of its middle, a fifth as wide, turned by 30 degrees: 78.66, 25 in the box. That is mirrored
    // and twice as wide, half as high: 42.68, 12.5 of 200 by 50. Turned a quarter around 300, 200: 312.5, 142.68.
    // The deep one has its middle at 40, 50 in the group, so at 30, 35 in the box, and at 140, 17.5 of 200 by 50.
    assert_eq!(wrote(&files, &[], main, 1), [
        "312.50,142.68 100.00,50.00 307.50,240.00 3.00,4.00",
        "322.50,142.68",
        // 80, 20 in the box.
        "325.00,140.00",
        "335.00,300.00",
        "325.00,140.00",
        "50.00,50.00"]);
}

#[test]
fn sorted_by_depth_at_each_step() {
    let ball = class("Dot", "  n = 0; t = 0;\n  update(dt: number) { this.t += dt; this.y = 50 + 40 * Math.sin(this.t * (1 + this.n / 10) + this.n); this.depth = this.y; }");
    let main = scene_class("  start() { for (let n = 0; n < 50; n++) this.add(\"Dot\", { x: n * 2, set: { color: `#0000${(n + 16).toString(16)}` } }).n = n; }");
    let mut g = game(&[("scenes/main", holding(&[])), ("Dot", dot("#ffffff"))], &[("scenes/main.ts", &main), ("library/Dot.ts", &ball)]);
    let mut orders = std::collections::BTreeSet::new();
    for _ in 0..200 {
        well(&mut g, 1);
        let mut want: Vec<(f64, String)> = { let w = g.world(); w.children(0).into_iter().map(|c| (w.get(c, Prop::Y), w.values(c)["color"].as_str().unwrap().to_owned())).collect() };
        want.sort_by(|a, b| a.0.total_cmp(&b.0));
        let want: Vec<String> = want.into_iter().map(|w| w.1).collect();
        assert_eq!(colors(&mut g), want);
        orders.insert(want);
    }
    assert!(orders.len() > 100, "{}", orders.len());
}

#[test]
fn scenes_get_their_data() {
    let main = scene_class("  start(data: any) { console.log(\"main\", data); this.ball.word = \"old\"; this.goto(\"next\", { lives: 3, ball: this.ball, twice: (n: number) => n * 2 }); }\n  onRemove() { console.log(\"main goes\", this.x, this.ball); this.goto(\"nowhere\"); }");
    let next = "import { Scene, game } from \"strobe\";\nimport { rounds } from \"../logic/rounds\";\nexport default class Next extends Scene {\n  start(data: any) {\n    this.at = game.steps;\n    console.log(game.scene, data === this.data, data.lives, data.twice(4), data.ball.x, data.ball.word, ++rounds.n);\n    if (data.lives === 3) { data.lives = 2; this.restart(); }\n  }\n}\n";
    let files = [("scenes/main", holding(&[on("Ball")])), ("scenes/next", labelled(holding(&[]), &[(1, "next")])), ("Ball", plain(1))];
    let mut g = game(&files, &[("scenes/main.ts", &main), ("scenes/next.ts", next), ("logic/rounds.ts", "export const rounds = { n: 0 };\n")]);
    assert_eq!(lines(&well(&mut g, 5)), ["main undefined", "main goes 0 undefined", "next true 3 8 50 old 1", "next true 2 8 50 old 2"]);
}

#[test]
fn the_last_goto_counts_and_a_missing_scene_is_told() {
    let main = "import { Scene, game } from \"strobe\";\nexport default class Main extends Scene {\n  start() { this.goto(\"a\", 1); this.goto(\"nowhere\", 2); }\n  update() { if (game.steps === 3) { this.goto(\"nowhere\"); this.goto(\"a\", 3); } console.log(game.steps, game.time * 60, game.scene); }\n  onRemove() { console.log(\"main goes\"); }\n}\n";
    let a = scene_class("  start(data: any) { console.log(\"a\", data); }");
    let mut g = game(&[("scenes/main", plain(9)), ("scenes/a", plain(1))], &[("scenes/main.ts", main), ("scenes/a.ts", &a)]);
    let out = steps(&mut g, 5);
    let warned = |list: &str| format!("Several scenes were asked for in one step: {list}. The last one counts.");
    assert_eq!(lines(&out), ["1 1 main", &warned("a, nowhere"), "2 2 main", "3 3 main", &warned("nowhere, a"), "main goes", "a 3"]);
    assert!(out.iter().any(|o| matches!(o, Out::Line { kind: Say::Warn, .. })));
    assert_eq!(troubles(&out), [":0:0 scenes/nowhere.scene.json is not there."]);
}

/// A ball, a button beside the menu, and a menu with a button and something that turns.
fn paused(menu_on_stage: bool) -> Game {
    let main = format!("import {{ Scene, game }} from \"strobe\";\nexport default class Main extends Scene {{\n  update() {{ if (game.steps === 5) {{ {}game.pause(); game.say(\"paused\", game.paused); }} }}\n}}\n",
        if menu_on_stage { "this.menu.visible = true; " } else { "this.add(\"Menu\", { x: 50, y: 50, name: \"menu\" }); " });
    let ball = class("Ball", "  update() { this.x++; }\n  onPress() { console.log(\"ball pressed\"); }\n  onOut() { console.log(\"ball left\"); }");
    let go = "import { Clip, game } from \"strobe\";\nexport default class Go extends Clip {\n  onPress() { console.log(\"resume\", game.steps); game.resume(); this.scene.menu.visible = false; }\n}\n";
    let hand = class("Hand", "  update() { this.x++; }");
    let menu = Scene { menu: true, ..timeline(60, 60.0, &[(1, &[on("Go"), named("Hand", "hand", 0.0)])]) };
    let mut scene = timeline(600, 60.0, &[(1, &[on("Ball")])]);
    if menu_on_stage { let mut l = layer(&[(1, &[on("Menu")])]); (l.id, l.hidden) = ("menu".into(), true); scene.layers.push(l); }
    let files = [("scenes/main", scene), ("Menu", menu), ("Ball", plain(600)), ("Go", labelled(plain(1), &[(1, "up")])), ("Hand", holding(&[on("Tick")])), ("Tick", plain(60))];
    game(&files, &[("scenes/main.ts", &main), ("library/Ball.ts", &ball), ("library/Go.ts", go), ("library/Hand.ts", &hand)])
}

#[test]
fn paused_only_the_menu_moves() {
    for on_stage in [false, true] {
        let mut g = paused(on_stage);
        // The mouse is held down on the ball when the menu comes up.
        assert_eq!(lines(&(0..5).flat_map(|_| g.step(mouse(true))).collect::<Vec<_>>()), ["paused true"]);
        let menu = child(&mut g, "menu");
        let [hand, go] = ["hand", "go"].map(|n| g.world().child(menu, n).unwrap());
        let tick = g.world().child(hand, "tick").unwrap();
        let ball = child(&mut g, "ball");
        let see = |g: &mut Game| { let w = g.world(); [w.get(0, Prop::Frame), w.get(ball, Prop::Frame), w.get(ball, Prop::X), w.get(menu, Prop::Frame), w.get(tick, Prop::Frame), w.get(hand, Prop::X)] };
        let before = see(&mut g);
        assert_eq!(lines(&well(&mut g, 20)), [""; 0]);
        let after = see(&mut g);
        assert_eq!(after[..3], before[..3]);
        for i in 3..6 { assert_eq!(after[i] - before[i], 20.0, "{i} {on_stage}"); }
        assert!(g.world().get(go, Prop::Frame) == 1.0);
        // Let go, nothing was pressed: it went down on the ball.
        assert_eq!(lines(&g.step(mouse(false))), [""; 0]);
        g.step(mouse(true));
        assert_eq!(lines(&g.step(mouse(false))), ["resume 5"]);
        well(&mut g, 10);
        let end = see(&mut g);
        for i in 0..3 { assert_eq!(end[i] - before[i], 10.0, "{i} {on_stage}"); }
    }
}

#[test]
fn another_scene_is_not_paused() {
    let main = "import { Scene, game } from \"strobe\";\nexport default class Main extends Scene {\n  start() { game.pause(); this.goto(\"a\"); }\n}\n";
    let a = "import { Scene, game } from \"strobe\";\nexport default class A extends Scene {\n  update() { console.log(game.paused, this.frame); }\n}\n";
    let mut g = game(&[("scenes/main", plain(1)), ("scenes/a", plain(9))], &[("scenes/main.ts", main), ("scenes/a.ts", a)]);
    assert_eq!(lines(&well(&mut g, 2)), ["false 2"]);
}

#[test]
fn adding_without_end_is_told() {
    let main = scene_class("  update() { for (let i = 0; i < 6000; i++) this.add(\"Ball\"); }");
    let mut g = game(&[("scenes/main", holding(&[])), ("Ball", plain(1))], &[("scenes/main.ts", &main)]);
    g.set_limit(std::time::Duration::from_secs(60));
    assert_eq!(troubles(&steps(&mut g, 4)).iter().map(|t| t.split_once(' ').unwrap().1).collect::<Vec<_>>(), ["There are more than 20,000 clips in this scene. Is something added in every step?"]);
    assert_eq!(g.world().children(0).len(), 20_000);
    // One that adds itself.
    let mut g = game(&[("scenes/main", holding(&[on("Ball")])), ("Ball", plain(1))], &[("library/Ball.ts", &class("Ball", "  start() { this.add(\"Ball\"); }"))]);
    let said = troubles(&steps(&mut g, 2));
    assert!(said.len() == 1 && said[0].ends_with("Ball would be in more than 32 clips. Does it add itself?"), "{said:?}");
}

#[test]
fn a_loop_that_tells_without_end_is_stopped() {
    let main = scene_class("  start() { this.on(\"a\", () => {}); while (true) this.tell(\"a\"); }\n  update() { this.ball.x = 7; }");
    let mut g = game(&[("scenes/main", holding(&[on("Ball")])), ("Ball", plain(1))], &[("scenes/main.ts", &main)]);
    g.set_limit(std::time::Duration::from_millis(100));
    let said = troubles(&steps(&mut g, 1));
    assert!(said.len() == 1 && said[0].contains("took longer than 0.1 seconds"), "{said:?}");
    assert_eq!(number(&mut g, "ball"), 7.0);
}

#[test]
fn a_press_on_the_way_to_another_scene_forgets_what_it_held() {
    let button = Shape { press: Some(Action::Goto("a".into())), ..on("Go") };
    let a = scene_class("  start() { this.go.on(\"press\", () => console.log(\"no\")); }");
    let files = [("scenes/main", holding(&[button])), ("scenes/a", holding(&[on("Go")])), ("Go", labelled(plain(1), &[(1, "up")]))];
    let mut g = game(&files, &[("scenes/a.ts", &a)]);
    g.step(mouse(true));
    g.step(mouse(false));
    assert_eq!(g.world().name(), "a");
    assert_eq!(lines(&(0..3).flat_map(|_| g.step(Input::default())).collect::<Vec<_>>()), [""; 0]);
}

/// Clips that come and go, and listen to each other.
#[test]
fn what_was_added_leaves_nothing_behind() {
    let ball = class("Ball", "  age = 0;\n  start() { this.scene.on(\"tick\", () => this.x++); this.on(\"press\", () => {}); }\n  update() { if (++this.age === 3) this.remove(); }");
    let main = scene_class("  update() { for (let i = 0; i < 20; i++) this.add(\"Ball\", { x: i }); this.tell(\"tick\"); }");
    let mut g = game(&[("scenes/main", holding(&[])), ("Ball", plain(1))], &[("scenes/main.ts", &main), ("library/Ball.ts", &ball)]);
    well(&mut g, 50);
    let before = g.memory();
    well(&mut g, 300);
    let after = g.memory();
    assert!(after < before + 5_000, "{before} bytes, then {after}");
}
