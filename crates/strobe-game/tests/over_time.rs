//! Moves over time, and code that waits for them.
mod common;
use common::*;
use serde_json::json;
use std::time::Instant;
use strobe_game::Prop;
use strobe_game::quick::Game;
use strobe_player::{Action, Kind, Painter, Scene, Shape};

/// A scene with a ball, whose middle is at 50, 50, and the code of both. The ball has the labels idle and squash.
fn with(main: &str, ball_code: &str) -> Game {
    game(&[("scenes/main", timeline(600, 60.0, &[(1, &[on("Ball")])])), ("Ball", ball())], &[("scenes/main.ts", &with_game(&scene_class(main))), ("library/Ball.ts", &with_game(&class("Ball", ball_code)))])
}
fn with_game(code: &str) -> String { code.replacen("import { ", "import { game, ", 1) }
fn said(g: &mut Game, n: usize) -> Vec<String> { lines(&well(g, n)).into_iter().map(str::to_owned).collect() }
fn x(g: &mut Game) -> f64 { get(g, "ball", Prop::X) }
/// Where the ball is after each step.
fn xs(g: &mut Game, n: usize) -> Vec<f64> { (0..n).map(|_| { well(g, 1); x(g) }).collect() }

#[test]
fn half_a_second_is_thirty_steps() {
    let mut g = with("", "  start() { this.x = 0; this.to({ x: 100, alpha: 0.5 }, 0.5, { ease: \"linear\" }).then((there) => console.log(there, this.x, game.steps)); }\n  update() { if (game.steps === 15) console.log(this.x); }");
    assert_eq!(said(&mut g, 15), ["50"]);
    assert_eq!(x(&mut g), 50.0);
    well(&mut g, 14);
    assert!(x(&mut g) < 100.0);
    assert_eq!(said(&mut g, 1), ["true 100 30"]);
    assert_eq!((x(&mut g), get(&mut g, "ball", Prop::Alpha)), (100.0, 0.5));
    // It is over, so nobody holds it any more.
    let ball = child(&mut g, "ball");
    g.world().set(ball, Prop::X, 7.0).unwrap();
    assert_eq!(xs(&mut g, 3), [7.0; 3]);
}

#[test]
fn every_ease_goes_from_0_to_1() {
    let names = ["linear", "in", "out", "in-out", "smooth", "in-back", "out-back", "in-out-back", "in-bounce", "out-bounce", "in-out-bounce"];
    let mut half = vec![];
    for name in names.iter().map(|n| format!("\"{n}\"")).chain(["(t: number) => t * t * t".into(), "undefined".into()]) {
        let mut g = with("", &format!("  start() {{ this.x = 0; this.to({{ x: 1 }}, 100, {{ ease: {name}, wait: 1 / 60 }}); }}"));
        assert_eq!(xs(&mut g, 1), [0.0], "{name}");
        let way = xs(&mut g, 6000);
        assert_eq!(way[5999], 1.0, "{name}");
        // Nothing jumps, not at the ends either.
        let far = std::iter::once(&0.0).chain(&way).zip(&way).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        assert!(far < 0.002, "{name} {far}");
        let (low, high) = way.iter().fold((0.0f64, 0.0f64), |(l, h), v| (l.min(*v), h.max(*v)));
        assert_eq!((low < -0.05, high > 1.05), (["\"in-back\"", "\"in-out-back\""].contains(&&*name), ["\"out-back\"", "\"in-out-back\""].contains(&&*name)), "{name} {low} {high}");
        half.push((way[2999] * 1000.0).round());
    }
    assert_eq!(half, [500.0, 250.0, 750.0, 500.0, 500.0, -88.0, 1088.0, 500.0, 234.0, 766.0, 500.0, 125.0, 750.0]);
}

#[test]
fn one_after_the_other_loses_no_step() {
    let mut g = with("", r#"  async start() {
    this.x = 0;
    await this.to({ x: 10 }, 0.1, { ease: "linear" });
    await this.to({ x: 0 }, 0.1, { ease: "linear" });
    console.log("back", game.steps);
    for (let i = 0; i < 10; i++) await this.to({ x: i }, 0.1);
    console.log("ten", game.steps);
    // 6.6 steps each: what is left of the last one counts for the next.
    for (let i = 0; i < 10; i++) await this.wait(0.11);
    console.log("parts", game.steps);
    for (let i = 0; i < 100; i++) await this.wait(0.001);
    console.log("tiny", game.steps);
  }"#);
    let way = xs(&mut g, 7);
    assert!((way[4] - 50.0 / 6.0).abs() < 1e-9 && way[5] == 10.0 && (way[6] - 50.0 / 6.0).abs() < 1e-9, "{way:?}");
    assert_eq!(said(&mut g, 200), ["back 12", "ten 72", "parts 138", "tiny 144"]);
}

#[test]
fn update_sees_the_new_place() {
    let mut g = with("  update() { if (game.steps === 1) this.ball.to({ x: 53 }, 0.05, { ease: \"linear\" }); console.log(this.ball.x); }", "");
    assert_eq!(said(&mut g, 5), ["50", "51", "52", "53", "53"]);
}

#[test]
fn all_that_can_be_moved() {
    let main = r#"  async start() {
    const b = this.ball;
    await b.to({ y: 1, w: 30, h: 40, turn: 370, alpha: 0, glow: 2, power: 9 }, 0.1);
    console.log(b.y, b.w, b.h, b.turn, b.alpha, b.glow, b.power);
    await b.to({ w: 7, scale: 2 }, 0);
    console.log(b.w, b.h);
    b.turn = 350;
    b.to({ turn: 10 }, 0.1, { short: true, ease: "linear" });
    await this.wait(0.05);
    console.log(b.turn);
    await this.wait(0.05);
    console.log(b.turn);
    b.x = 50;
    const p = b.from({ x: 0 }, 0.1, { ease: "linear", wait: 0.1 });
    console.log(b.x);
    await this.wait(0.1);
    console.log(b.x);
    await this.wait(0.05);
    console.log(b.x, await p, b.x);
    b.from({ x: 0 }, 0.1);
    console.log(b.x);
  }"#;
    let files = [("scenes/main", holding(&[on("Ball")])), ("Ball", with_settings(plain(1), json!([{ "name": "power", "type": "number", "value": 3 }])))];
    let mut g = game(&files, &[("scenes/main.ts", &scene_class(main)), ("library/Ball.ts", &class("Ball", "  glow = 1;"))]);
    assert_eq!(said(&mut g, 60), ["1 30 40 370 0 2 9", "7 200", "360", "10", "50", "0", "25 true 50", "0"]);
}

#[test]
fn the_start_is_read_after_the_wait() {
    let mut g = with("", "  start() { this.to({ x: 100 }, 0.1, { wait: 0.1, ease: \"linear\" }); }\n  update() { if (game.steps === 3) this.x = 40; }");
    let way = xs(&mut g, 12);
    assert_eq!((way[1], way[5], way[8].round(), way[11]), (50.0, 40.0, 70.0, 100.0));
}

#[test]
fn the_later_move_takes_over() {
    let mut g = with("", r#"  async start() {
    const note = (name: string, p: Promise<any>) => p.then((there) => console.log(name, there, game.steps));
    note("x", this.to({ x: 100 }, 0.2));
    note("xy", this.to({ x: 200, y: 90 }, 0.2));
    // Until it begins it takes nothing.
    note("late", this.to({ y: 10, x: 60 }, 0.1, { wait: 0.1 }));
    note("size", this.to({ w: 10 }, 0.2));
    note("scale", this.to({ scale: 2 }, 0.1));
  }"#);
    assert_eq!(said(&mut g, 1), ["x false 1", "size false 1"]);
    // That of x and y has nothing left when the late one begins.
    assert_eq!(said(&mut g, 5), ["xy false 6", "scale true 6"]);
    assert_eq!(said(&mut g, 20), ["late true 12"]);
    assert_eq!((x(&mut g), get(&mut g, "ball", Prop::Y), get(&mut g, "ball", Prop::W)), (60.0, 10.0, 200.0));
    // One that has lost only a part comes when it would have.
    let mut g = with("", "  start() { this.to({ x: 100, y: 0 }, 0.2).then((there) => console.log(there, this.x, this.y, game.steps)); this.to({ x: 0 }, 0.1); }");
    assert_eq!(said(&mut g, 20), ["false 0 0 12"]);
}

#[test]
fn halted_where_it_is() {
    let mut g = with("", r#"  start() {
    this.x = this.y = 0;
    this.to({ x: 60, y: 60 }, 1, { ease: "linear" }).then((there) => console.log("both", there, game.steps));
    this.to({ turn: 90 }, 1, { wait: 1 }).then((there) => console.log("turn", there, game.steps));
    this.wait(0.5).then(() => console.log("wait", game.steps));
  }
  update() { if (game.steps === 10) this.halt("x"); if (game.steps === 20) this.halt(); }"#);
    assert_eq!(said(&mut g, 200), ["both false 20", "turn false 20", "wait 30"]);
    assert_eq!((x(&mut g), get(&mut g, "ball", Prop::Y), get(&mut g, "ball", Prop::Turn)), (10.0, 20.0, 0.0));
}

#[test]
fn nothing_goes_on_in_a_clip_that_is_gone() {
    let ball = r#"  async start() { this.a(); this.b(); this.c(); this.d(); }
  async a() { await this.to({ x: 100 }, 0.2); console.log("no a"); }
  async b() { await this.wait(0.2); console.log("no b"); }
  async c() { await this.next("remove"); console.log("no c"); }
  async d() { await this.scene.wait(0.2); console.log("no d"); }"#;
    for go in ["this.ball.remove()", "this.goto(\"main\")", "this.restart()", "this.play(12)"] {
        let main = with_game(&scene_class(&format!("  start() {{ if (game.steps > 9) this.ball.halt(); }}\n  update() {{ if (game.steps === 9) {{ this.old = this.ball; {go}; }} }}")));
        // The ball is there until frame 10, and only once in the game.
        let scene = timeline(20, 1.0, &[(1, &[on("Ball")]), (10, &[])]);
        let ball = with_game(&class("Ball", &ball.replace("async start() {", "async start() { if (game.steps > 9) return;")));
        let mut g = game(&[("scenes/main", scene), ("Ball", plain(1))], &[("scenes/main.ts", &main), ("library/Ball.ts", &ball)]);
        assert_eq!(said(&mut g, 60), [""; 0], "{go}");
    }
    // What it is asked to do afterwards never comes either.
    let mut g = with("  start() { const b = this.ball; b.remove(); for (const p of [b.to({ x: 1 }, 0), b.wait(0), b.ended(), b.next(\"press\")]) p.then(() => console.log(\"no\")); b.halt(); }", "");
    assert_eq!(said(&mut g, 5), [""; 0]);
}

#[test]
fn one_that_is_taken_away_by_another_that_waited() {
    // Both are due in the same step.
    let mut g = with("  async start() { await this.wait(0.1); console.log(\"first\"); this.ball.remove(); }", "  async start() { await this.wait(0.1); console.log(\"no\"); }");
    assert_eq!(said(&mut g, 20), ["first"]);
}

#[test]
fn all_together() {
    let main = scene_class("  async start() {\n    const all = [];\n    for (let i = 0; i < 20; i++) all.push(this.add(\"Ball\", { x: i }).to({ y: i }, i / 60));\n    const there = await Promise.all(all);\n    console.log(there.length, there.every((t) => t), this.frame, this.all(\"Ball\").every((b: any) => b.x === b.y));\n  }");
    let mut g = game(&[("scenes/main", plain(100)), ("Ball", plain(1))], &[("scenes/main.ts", &main)]);
    assert_eq!(said(&mut g, 40), ["20 true 20 true"]);
}

#[test]
fn when_a_part_has_ended() {
    let mut g = with("", r#"  async start() {
    this.play("squash", { once: true });
    await this.ended();
    console.log("once", this.frame, this.playing, game.steps);
    await this.ended();
    console.log("nothing plays", game.steps);
    this.play("squash", { once: true, then: "idle" });
    await this.ended();
    console.log("then", this.part, this.playing, game.steps);
    this.play("squash", { once: true, then: "idle" });
    await this.ended();
    console.log("again", this.part, game.steps);
  }"#);
    // Three frames, and it is over when the fourth would come.
    assert_eq!(said(&mut g, 60), ["once 6 false 4", "nothing plays 4", "then idle true 7", "again idle 10"]);
    // In the step in which a part ends another one is begun: the end of the first is not that of the second.
    let main = calling(timeline(60, 60.0, &[(1, &[on("Ball")])]), 5, Action::Call("again".into()));
    let code = scene_class("  start() { this.ball.play(\"squash\", { once: true }); }\n  update() { if (this.frame === 2) this.ball.play(\"squash\", { once: true }); }\n  async again() { const b = this.ball; b.play(\"squash\", { once: true }); await b.ended(); console.log(this.frame, b.playing); }");
    let mut g = game(&[("scenes/main", main), ("Ball", ball())], &[("scenes/main.ts", &code)]);
    assert_eq!(said(&mut g, 40), ["8 false"]);
}

#[test]
fn the_next_press() {
    let mut g = with("  async start() { const at = await this.ball.next(\"press\"); console.log(\"pressed\", at.x, at.y); console.log(\"hit\", await this.next(\"hit\")); }\n  update() { this.tell(\"hit\", this.frame); }", "");
    let click = |g: &mut Game| { let mut out = g.step(mouse(true)); out.extend(g.step(mouse(false))); assert_eq!(troubles(&out), [""; 0]); lines(&out).join(", ") };
    well(&mut g, 2);
    assert_eq!(click(&mut g), "pressed 50 50");
    assert_eq!(said(&mut g, 1), ["hit 6"]);
    assert_eq!(click(&mut g), "");
}

#[test]
fn a_bar_follows_its_setting() {
    let bar = Shape { fill: Some("#00ff00".into()), tie: [("opacity".to_owned(), "health".to_owned())].into(), ..Shape::new("bar", Kind::Rect, 0.0, 0.0, 100.0, 100.0) };
    let clip = with_settings(timeline(1, 60.0, &[(1, &[bar])]), json!([{ "name": "health", "type": "number", "value": 1, "min": 0, "max": 1 }]));
    let main = scene_class("  async start() { this.bar.health = 0.8; await this.bar.to({ health: 0.2 }, 0.1, { ease: \"linear\" }); console.log(this.bar.health); await this.bar.to({ health: 1 }, 0.2, { ease: \"out-back\" }); console.log(this.bar.health); }");
    let mut g = game(&[("scenes/main", holding(&[on("Bar")])), ("Bar", clip)], &[("scenes/main.ts", &main)]);
    // How strong its colour is painted, in hundredths.
    let strong = |g: &mut Game| { let (mut p, mut w) = (Painter::new(), g.world()); w.paint(&mut p, 100.0, 100.0); p.finish(); p.mesh.vertices.iter().map(|v| v.color[3]).fold(0.0, f32::max) * 100.0 };
    well(&mut g, 3);
    assert_eq!(strong(&mut g).round(), 50.0);
    assert_eq!(said(&mut g, 3), ["0.2"]);
    assert_eq!(strong(&mut g).round(), 20.0);
    // The curve goes too far, which the setting does not take.
    assert_eq!(said(&mut g, 12), ["1"]);
    assert_eq!(strong(&mut g).round(), 100.0);
}

#[test]
fn a_paused_game_stands_still() {
    let menu = Scene { menu: true, ..timeline(1, 60.0, &[(1, &[on("Hand")])]) };
    let files = [("scenes/main", holding(&[on("Ball")])), ("Ball", plain(1)), ("Menu", menu), ("Hand", plain(1))];
    let main = with_game(&scene_class("  start() { this.ball.to({ x: 110 }, 1, { ease: \"linear\" }); }\n  update() { if (game.steps === 10) { this.add(\"Menu\"); game.pause(); } }"));
    let hand = with_game(&class("Hand", "  async start() { await this.to({ x: 90 }, 0.5); console.log(\"hand\", this.scene.ball.x, game.steps); game.resume(); }"));
    let mut g = game(&files, &[("scenes/main.ts", &main), ("library/Hand.ts", &hand)]);
    assert_eq!(said(&mut g, 40), ["hand 60 10"]);
    well(&mut g, 49);
    assert!(x(&mut g) < 110.0);
    well(&mut g, 1);
    assert_eq!(x(&mut g), 110.0);
}

#[test]
fn mistakes_after_an_await_have_their_place() {
    let mut g = with("", "  async start() {\n    await this.wait(0.05);\n    nothing.here;\n  }\n  other() {\n    this.wait(0.1).then(() => {\n      null.x;\n    });\n  }\n  onPress() { Promise.reject(new Error(\"mine\")).catch(() => {}); }\n  update() { if (game.steps === 1) { this.other(); this.onPress(); } }");
    assert_eq!(troubles(&steps(&mut g, 2)), [""; 0]);
    assert_eq!(troubles(&steps(&mut g, 1)), ["library/Ball.ts:5:5 nothing is not defined"]);
    let out = troubles(&steps(&mut g, 20));
    assert!(out.len() == 1 && out[0].starts_with("library/Ball.ts:9:"), "{out:?}");
}

#[test]
fn what_cannot_be_moved_says_why() {
    let main = r#"  word = "a";
  update() {
    const b = this.ball, all = [
      () => b.to({ frame: 5 }, 1),
      () => b.to({ word: 5 }, 1),
      () => b.to({ x: "5" }, 1),
      () => b.to({ x: 0 / 0 }, 1),
      () => b.to(5, 1),
      () => b.to({ x: 5 }),
      () => b.to({ x: 5 }, 1, { ease: "inn" }),
      () => b.to({ x: 5 }, 1, { delay: 1 }),
      () => this.to({ x: 5 }, 1),
      () => b.wait(-1),
      () => b.next(),
      () => b.halt(5),
      () => b.to({ x: 5 }, 1, { ease: () => "a" }),
      () => b.to({ y: 5 }, 1, { ease: () => { throw new Error("own"); } }).then((there: any) => console.log(there)),
    ];
    all[this.n = (this.n ?? -1) + 1]?.();
  }"#;
    let mut g = with(main, "");
    let out = steps(&mut g, 20);
    let said = troubles(&out);
    let says: Vec<&str> = said.iter().map(|s| s.split_once(' ').unwrap().1).collect();
    assert_eq!(says, [
        "to cannot move frame. It moves x, y, w, h, scale, turn, alpha and numbers of the clip's own.",
        "to cannot move word. It moves x, y, w, h, scale, turn, alpha and numbers of the clip's own.",
        "x takes a number, not \"5\".",
        "x became NaN in scenes/main.ts:9.",
        "to takes numbers such as { x: 400 }, not 5.",
        "to takes seconds, such as 0.5, not undefined.",
        "There is no ease \"inn\". There are linear, in, out, smooth, in-out, in-back, out-back, in-out-back, in-bounce, out-bounce, in-out-bounce, or give a function.",
        "to does not take delay. It takes ease, wait and short.",
        "A scene cannot be moved. Put the things in a clip and move that.",
        "wait takes seconds, such as 0.5, not -1.",
        "next takes the name of an event, not undefined.",
        "halt takes the name of a number such as \"x\", not 5.",
        "The ease of a move gave \"a\". It takes a number from 0 to 1 and gives one.",
        "own"]);
    assert_eq!(lines(&out), ["false"]);
}

#[test]
fn waiting_without_end_is_told_once() {
    let mut g = with("", "  async start() { while (true) await this.wait(0); }\n  update() { this.x += 1; }");
    assert_eq!(troubles(&steps(&mut g, 5)), [":0:0 Something waits for itself without end. Is there a loop that awaits nothing, or 0 seconds?"]);
    assert_eq!(x(&mut g), 55.0);
}

#[test]
fn an_ease_that_never_ends_is_stopped() {
    let mut g = with("", "  start() { this.to({ x: 1 }, 1, { ease: () => { while (true); } }).then((there) => console.log(there)); }\n  update() { this.y += 1; }");
    g.set_limit(std::time::Duration::from_millis(100));
    let out = steps(&mut g, 5);
    let said = troubles(&out);
    assert!(said.len() == 1 && said[0].ends_with(" to in library/Ball.ts took longer than 0.1 seconds. Is there a loop that never ends?"), "{said:?}");
    assert_eq!(lines(&out), ["false"]);
    assert_eq!(get(&mut g, "ball", Prop::Y), 55.0);
}

#[test]
fn a_hundred_thousand_moves_leave_nothing_behind() {
    // Each engine counts its own memory, so four games can share the work: 100 clips with a move each in 250 steps.
    let games: Vec<_> = (0..4).map(|_| std::thread::spawn(|| {
        let ball = class("Ball", "  async start() { for (let i = 0; ; i++) await this.to({ x: i }, 1 / 60); }\n  update() { this.to({ y: 5 }, 1); }");
        let all: Vec<Shape> = (0..100).map(|i| named("Ball", &format!("b{i}"), i as f32)).collect();
        let mut g = game(&[("scenes/main", holding(&all)), ("Ball", plain(1))], &[("library/Ball.ts", &ball)]);
        well(&mut g, 50);
        let before = g.memory();
        well(&mut g, 250);
        assert_eq!(get(&mut g, "b7", Prop::X), 299.0);
        let after = g.memory();
        // The lists of a hundred clips may just be a little longer. That is less than a byte for each move.
        assert!(after < before + 25_000, "{before} bytes, then {after}");
    })).collect();
    for g in games { g.join().unwrap(); }
}

#[test]
fn the_same_moves_twice() {
    let play = || {
        let ball = class("Ball", "  async start() { for (let i = 1; ; i++) { await this.to({ x: (i * 37) % 200, turn: i * 50 }, 0.07 + (i % 5) / 9, { ease: \"in-out-back\" }); if (i % 3 === 0) this.to({ y: this.x }, 0.5, { ease: \"out-bounce\" }); if (i === 9) this.scene.add(\"Ball\", { x: this.x }); await this.wait(0.013); } }");
        let mut g = game(&[("scenes/main", holding(&[on("Ball"), named("Ball", "two", 30.0)])), ("Ball", plain(1))], &[("library/Ball.ts", &ball)]);
        let mut places = vec![];
        for _ in 0..600 { well(&mut g, 1); let w = g.world(); for c in w.children(0) { places.push((c, Prop::ALL.map(|p| w.get(c, p).to_bits()))); } }
        places
    };
    let one = play();
    assert!(one.len() > 1300 && one == play(), "{}", one.len());
}

/// Prints what a step takes: `cargo test --release -p strobe-game --features quick --test over_time -- --ignored --nocapture`.
#[test]
#[ignore = "only measures"]
fn a_thousand_moves() {
    let time = |code: &str| {
        let all: Vec<Shape> = (0..1000).map(|i| named("Ball", &format!("b{i}"), i as f32)).collect();
        let mut g = game(&[("scenes/main", holding(&all)), ("Ball", plain(1))], &[("library/Ball.ts", &class("Ball", code))]);
        well(&mut g, 60);
        let start = Instant::now();
        well(&mut g, 600);
        start.elapsed() / 600
    };
    let (with, without) = (time("  start() { this.to({ x: 500 }, 1000); }"), time(""));
    println!("{with:?} a step with 1,000 moves, {without:?} without");
}

#[test]
fn a_number_flies_up_and_fades() {
    let text = Shape { text: Some("+{value}".into()), fill: Some("#000000".into()), ..Shape::new("t", Kind::Text, 0.0, 0.0, 100.0, 40.0) };
    let number = with_settings(holding(std::slice::from_ref(&text)), json!([{ "name": "value", "type": "number", "value": 1 }]));
    let code = scene_class("  start() { this.add(\"Number\", { x: 50, y: 50, name: \"n\", set: { value: 25 } }).to({ y: 20, alpha: 0 }, 0.5, { ease: \"linear\" }); }");
    let mut g = game(&[("scenes/main", holding(&[])), ("Number", number)], &[("scenes/main.ts", &code)]);
    let mut p = Painter::new();
    let mut look = |g: &mut Game| {
        g.world().paint(&mut p, 100.0, 100.0);
        let v = &p.mesh.vertices;
        (v.len(), v.iter().map(|v| v.pos[1]).fold(f32::MAX, f32::min), v.first().map_or(0.0, |v| v.color[3]))
    };
    well(&mut g, 1);
    let first = look(&mut g);
    well(&mut g, 14);
    let half = look(&mut g);
    // The same letters, higher and half seen through.
    assert!(first.0 > 0 && first.0 == half.0, "{first:?} {half:?}");
    assert!((first.1 - half.1 - 14.0).abs() < 1.1 && first.2 > 0.9 && (half.2 - 0.5).abs() < 0.05, "{first:?} {half:?}");
    let id = child(&mut g, "n");
    assert_eq!(g.world().values(id)["value"], 25);
    well(&mut g, 20);
    assert_eq!(look(&mut g).0, 0);
}
