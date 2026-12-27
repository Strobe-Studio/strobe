//! Keys and the pointer, as a game's code sees them.
mod common;
use common::*;
use strobe_game::quick::{Game, Out};
use strobe_game::{Finger, Input, Key, Prop};
use strobe_player::Scene;

fn down(keys: &[Key]) -> Input { Input { keys_down: keys.to_vec(), ..Default::default() } }
fn up(keys: &[Key]) -> Input { Input { keys_up: keys.to_vec(), ..Default::default() } }
fn at(x: f32, y: f32, down: bool) -> Finger { Finger { x, y, down, here: true, ..Default::default() } }
fn touch(id: u32, x: f32, down: bool) -> Finger { Finger { id, x, y: 5.0, down, touch: true, here: false } }
fn hand(fingers: &[Finger]) -> Input { Input { fingers: fingers.to_vec(), ..Default::default() } }

/// A scene whose code writes this in every step.
fn telling(files: &[(&str, Scene)], what: &str) -> Game {
    let main = format!("import {{ Scene, keys, pointer }} from \"strobe\";\nexport default class Main extends Scene {{\n  update() {{ console.log({what}); }}\n}}\n");
    game(files, &[("scenes/main.ts", &main)])
}
fn empty() -> [(&'static str, Scene); 1] { [("scenes/main", holding(&[]))] }
/// One line for each step.
fn told(g: &mut Game, input: Vec<Input>) -> Vec<String> {
    let out: Vec<Out> = input.into_iter().flat_map(|i| g.step(i)).collect();
    assert_eq!(troubles(&out), [""; 0]);
    lines(&out).into_iter().map(str::to_owned).collect()
}

#[test]
fn keys_go_down_and_up() {
    let mut g = telling(&empty(), "+keys.down(\"left\"), +keys.hit(\"left\"), +keys.up(\"left\"), +keys.down(\"space\"), keys.typed");
    let left = [Key::Left];
    assert_eq!(told(&mut g, vec![
        Input::default(), down(&left), Input::default(), Input { typed: "ab".into(), ..down(&[Key::Space]) }, up(&left), Input::default(),
        // Pressed and let go within one step.
        Input { keys_up: left.to_vec(), ..down(&left) }, Input::default(),
    ]), ["0 0 0 0 ", "1 1 0 0 ", "1 0 0 0 ", "1 0 0 1 ab", "0 0 1 1 ", "0 0 0 1 ", "0 1 1 1 ", "0 0 0 1 "]);
}

#[test]
fn every_clip_sees_the_same() {
    // Those that ask in start(), in an event, in update() and behind an await are in the same step.
    let ball = "import { Clip, keys, pointer } from \"strobe\";\nexport default class Ball extends Clip {\n  start() { this.tell2(\"start\"); }\n  onRelease() { this.tell2(\"release\"); }\n  async update() { this.tell2(\"update\"); await null; this.tell2(\"later\"); }\n  tell2(at: string) { if (keys.hit(\"a\") || pointer.up) console.log(at, keys.hit(\"a\"), pointer.x, pointer.up); }\n}\n";
    let mut g = game(&[("scenes/main", holding(&[on("Ball")])), ("Ball", plain(1))], &[("library/Ball.ts", ball)]);
    let first = Input { fingers: vec![at(20.0, 30.0, false)], ..down(&[Key::A]) };
    // The ball reacts from the second step on.
    assert_eq!(told(&mut g, vec![first, hand(&[at(20.0, 30.0, true)]), hand(&[at(40.0, 30.0, false)]), Input::default()]),
        ["start true 20 false", "update true 20 false", "later true 20 false", "release false 40 true", "update false 40 true", "later false 40 true"]);
}

#[test]
fn an_unknown_key_is_an_error_with_a_hint() {
    for (name, says) in [
        ("\"arrowleft\"", "There is no key arrowleft. Did you mean left?"),
        ("\"ArrowUp\"", "There is no key ArrowUp. Did you mean up?"),
        ("\"KeyA\"", "There is no key KeyA. Did you mean a?"),
        ("\"ShiftLeft\"", "There is no key ShiftLeft. Did you mean shift?"),
        ("\"Control\"", "There is no key Control. Did you mean ctrl?"),
        ("\" \"", "There is no key  . Did you mean space?"),
        ("\"spcae\"", "There is no key spcae. Did you mean space?"),
        ("\"f5\"", "There is no key f5."),
        ("7", "keys.hit takes the name of a key such as \"left\", not 7."),
    ] {
        let mut g = telling(&empty(), &format!("keys.hit({name} as any)"));
        let found = troubles(&g.step(Input::default()));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("scenes/main.ts:3:") && found[0].ends_with(&format!(" {says}")), "{found:?}");
    }
}

#[test]
fn the_mouse() {
    let mut g = telling(&empty(), "pointer.x, pointer.y, +pointer.down, +pointer.hit, +pointer.up, +pointer.here, pointer.all.length");
    assert_eq!(told(&mut g, vec![
        Input::default(), hand(&[at(10.0, 20.0, false)]), hand(&[at(10.0, 20.0, true)]), hand(&[at(30.5, 20.0, true)]), Input::default(), hand(&[at(30.5, 20.0, false)]), Input::default(),
        // Pressed and let go within one step.
        hand(&[at(5.0, 6.0, true), at(5.0, 6.0, false)]),
        // Gone from the game, it was last where it was.
        hand(&[Finger { x: -1e6, y: -1e6, ..Default::default() }]),
    ]), ["0 0 0 0 0 0 0", "10 20 0 0 0 1 1", "10 20 1 1 0 1 1", "30.5 20 1 0 0 1 1", "30.5 20 1 0 0 1 1", "30.5 20 0 0 1 1 1", "30.5 20 0 0 0 1 1", "5 6 0 1 1 1 1", "5 6 0 0 0 0 0"]);
}

#[test]
fn the_wheel_is_that_of_one_step() {
    let mut g = telling(&empty(), "pointer.wheel");
    let turned = |wheel| Input { wheel, ..Default::default() };
    assert_eq!(told(&mut g, vec![turned(1.0), turned(-2.5), Input::default()]), ["1", "-2.5", "0"]);
}

#[test]
fn two_fingers_in_their_order() {
    let mut g = telling(&empty(), "pointer.x, +pointer.down, +pointer.hit, +pointer.up, \"|\", pointer.all.map((f) => `${f.id}:${f.x}${f.down ? \" down\" : \"\"}${f.hit ? \" hit\" : \"\"}${f.up ? \" up\" : \"\"}`).join(\", \")");
    assert_eq!(told(&mut g, vec![
        // The higher number came first.
        hand(&[touch(7, 10.0, true), touch(2, 50.0, true)]),
        hand(&[touch(2, 60.0, true)]),
        // The second one does not become the first when that goes.
        hand(&[touch(7, 10.0, false)]),
        Input::default(),
        hand(&[touch(7, 20.0, true)]),
        hand(&[touch(7, 20.0, false), touch(2, 60.0, false)]),
        Input::default(),
        // A mouse that lies still, and one that moves.
        hand(&[at(90.0, 0.0, false)]),
        hand(&[touch(3, 30.0, true), touch(3, 30.0, false)]),
        hand(&[at(90.0, 0.0, false)]),
        hand(&[at(91.0, 0.0, false)]),
    ]), [
        "10 1 1 0 | 7:10 down hit, 2:50 down hit",
        "10 1 0 0 | 7:10 down, 2:60 down",
        "10 0 0 1 | 7:10 up, 2:60 down",
        "10 0 0 0 | 2:60 down",
        "20 1 1 0 | 2:60 down, 7:20 down hit",
        "20 0 0 1 | 2:60 up, 7:20 up",
        "20 0 0 0 | ",
        "90 0 0 0 | 0:90",
        "30 0 1 1 | 0:90, 3:30 hit up",
        "30 0 0 0 | 0:90",
        "91 0 0 0 | 0:91",
    ]);
}

#[test]
fn a_press_on_a_button_says_so() {
    let files = [("scenes/main", holding(&[named("Ball", "ball", 0.0), named("Button", "button", 200.0)])), ("Ball", plain(1)), ("Button", labelled(plain(1), &[(1, "up")]))];
    let mut g = telling(&files, "+pointer.hit, +pointer.up, pointer.on === null ? \"nothing\" : pointer.on.name");
    let on = |x, down| hand(&[at(x, 50.0, down)]);
    // The ball has no code, so it does not react.
    assert_eq!(told(&mut g, vec![on(50.0, false), on(50.0, true), on(50.0, false), on(250.0, true), on(50.0, true), on(50.0, false), Input::default()]),
        ["0 0 nothing", "1 0 nothing", "0 1 nothing", "1 0 button", "0 0 button", "0 1 button", "0 0 nothing"]);
    // One that has gone in the meantime still got the press.
    let main = scene_class("  start() { this.ball.on(\"release\", () => this.ball.remove()); }\n  update() { if (pointer.hit || pointer.up) console.log(pointer.on?.name, this.ball === undefined); }").replace("{ Scene }", "{ Scene, pointer }");
    let mut g = game(&files, &[("scenes/main.ts", &main)]);
    assert_eq!(told(&mut g, vec![Input::default(), on(50.0, true), on(50.0, false)]), ["ball false", "ball true"]);
}

#[test]
fn a_paused_game_does_not_keep_hits() {
    let main = scene_class("  update() {\n    console.log(+keys.hit(\"space\"), +keys.down(\"space\"));\n    if (keys.hit(\"p\")) { game.pause(); }\n  }").replace("{ Scene }", "{ Scene, game, keys }");
    let menu = "import { Clip, game, keys } from \"strobe\";\nexport default class Menu extends Clip {\n  update() { if (keys.hit(\"escape\")) game.resume(); }\n}\n";
    let files = [("scenes/main", holding(&[on("Menu")])), ("Menu", Scene { menu: true, ..plain(1) })];
    let mut g = game(&files, &[("scenes/main.ts", &main), ("library/Menu.ts", menu)]);
    assert_eq!(told(&mut g, vec![down(&[Key::P]), down(&[Key::Space]), down(&[Key::Escape]), Input::default(), up(&[Key::Space]), down(&[Key::Space])]), ["0 0", "0 1", "0 0", "1 1"]);
}

#[test]
fn the_same_input_gives_the_same_game() {
    let ball = "import { Clip, keys, pointer } from \"strobe\";\nexport default class Ball extends Clip {\n  update(dt: number) {\n    if (keys.down(\"right\")) this.x += 240 * dt;\n    if (keys.hit(\"space\")) this.turn += 15;\n    this.y += pointer.wheel * 3;\n    if (pointer.hit && !pointer.on) this.to({ y: pointer.y }, 0.2);\n    for (const f of pointer.all) this.alpha = f.x / 100;\n  }\n}\n";
    let run = || {
        let mut g = game(&[("scenes/main", holding(&[on("Ball")])), ("Ball", plain(1))], &[("library/Ball.ts", ball)]);
        let mut places = vec![];
        for i in 0..300u32 {
            let mut input = Input { wheel: (i % 7) as f32 * 0.1, ..Default::default() };
            if i % 20 == 3 { input.keys_down.push(Key::Right); }
            if i % 20 == 12 { input.keys_up.push(Key::Right); }
            if i % 9 == 0 { input.keys_down.push(Key::Space); input.keys_up.push(Key::Space); }
            if i % 11 < 2 { input.fingers.push(at((i % 90) as f32 + 0.3, (i % 50) as f32, i % 11 == 0)); }
            assert_eq!(troubles(&g.step(input)), [""; 0]);
            places.push([Prop::X, Prop::Y, Prop::Turn, Prop::Alpha].map(|p| get(&mut g, "ball", p).to_bits()));
        }
        places
    };
    let first = run();
    assert_eq!(first, run());
    assert_ne!(first[0], first[299]);
}
