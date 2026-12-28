//! Sounds from code and frames, as a list of what whoever plays them is asked for. Nothing is heard here.
mod common;
use common::*;
use std::fs;
use strobe_code::open::open as open_project;
use strobe_core::Project;
use strobe_game::quick::{Game, Out};
use strobe_game::Sound;
use strobe_player::Action;

const FILES: [(&str, &str); 7] = [("audio/bounce.wav", "0.5"), ("audio/hum.ogg", "2"), ("audio/steps/gravel-1.wav", "0.1"), ("audio/theme.wav", "1"), ("music/theme.mp3", "60"), ("music/fight.mp3", "60"), ("audio/tick.wav", "0.01")];

/// A scene with a ball, whose middle is at 50 of 100, and the code of both.
fn with(main: &str, ball: &str) -> Game {
    let import = |code: String| code.replacen("import { ", "import { game, random, sounds, ", 1);
    let (main, ball) = (import(scene_class(main)), import(class("Ball", ball)));
    let code: Vec<(&str, &str)> = [("scenes/main.ts", main.as_str()), ("library/Ball.ts", ball.as_str())].into_iter().chain(FILES).collect();
    game(&[("scenes/main", holding(&[on("Ball")])), ("scenes/other", holding(&[])), ("Ball", plain(6))], &code)
}
fn heard(out: &[Out]) -> Vec<Sound> { out.iter().filter_map(|o| if let Out::Sound(s) = o { Some(s.clone()) } else { None }).collect() }
/// One line for each, with the step from 1: "3 +1 audio/bounce.wav", "4 =1 0.5", "9 -1 0.2".
fn told(g: &mut Game, n: usize) -> Vec<String> {
    (1..=n).flat_map(|step| heard(&well(g, 1)).into_iter().map(move |s| match s {
        Sound::Start { number, path, .. } => format!("{step} +{number} {path}"),
        Sound::Volume { number, volume } => format!("{step} ={number} {}", (volume * 100.0).round() / 100.0),
        Sound::End { number, fade } => format!("{step} -{number} {fade}"),
    })).collect()
}

#[test]
fn a_ball_bounces_three_times() {
    let mut g = with("", r#"  start() { this.y = 0; this.speed = 0; this.left = 3; }
  update(dt) {
    if (!this.left) return;
    this.speed += 1000 * dt;
    this.y += this.speed * dt;
    if (this.y < 100) return;
    this.y = 100; this.speed *= -0.5; this.left--;
    this.sound("bounce", { volume: this.left / 2, pan: -0.3, speed: 1.2 });
  }"#);
    let mut all = vec![];
    for step in 1..200 { for s in heard(&well(&mut g, 1)) { all.push((step, s)); } }
    assert_eq!(all.len(), 3, "{all:?}");
    // It falls for sqrt(2 * 100 / 1000) seconds, and then jumps for as long, and half as long.
    assert_eq!(all.iter().map(|(step, _)| *step).collect::<Vec<_>>(), [27, 54, 67], "{all:?}");
    let volumes: Vec<f32> = all.iter().map(|(_, s)| match s { Sound::Start { path, volume, pan, speed, repeat: false, music: false, .. } if path == "audio/bounce.wav" && *pan == -0.3 && *speed == 1.2 => *volume, s => panic!("{s:?}") }).collect();
    assert_eq!(volumes, [1.0, 0.5, 0.0]);
}

#[test]
fn it_plays_until_it_is_over_or_stopped() {
    let mut g = with("", r#"  start() {
    this.one = this.sound("bounce"); this.fast = this.sound("bounce", { speed: 2 }); this.two = this.sound("hum", { loop: true });
    this.never = this.sound("tick"); this.never.stop();
  }
  update() {
    const s = game.steps;
    if (s === 1) console.log(this.one.playing, this.never.playing, this.two.volume);
    if (s === 15 || s === 16 || s === 30 || s === 31) console.log(s, this.fast.playing, this.one.playing);
    if (s === 40) { this.two.volume = 0.2; this.two.volume = 9; console.log(this.two.volume); }
    if (s === 500) { console.log(this.two.playing); this.two.stop(0.2); console.log(this.two.playing); this.two.volume = 1; this.one.stop(); }
  }"#);
    let out = well(&mut g, 600);
    assert_eq!(lines(&out), ["true false 1", "15 true true", "16 false true", "30 false true", "31 false false", "4", "true", "false"]);
    let all = heard(&out);
    assert!(all.len() == 5 && matches!(all[..], [Sound::Start { number: 1, .. }, Sound::Start { number: 2, .. }, Sound::Start { number: 3, repeat: true, .. }, Sound::Volume { number: 3, volume: 4.0 }, Sound::End { number: 3, fade: 0.2 }]), "{all:?}");
}

#[test]
fn only_so_many_at_once() {
    // Of one file: a new one for each step ends the oldest of the last 50 ms, which are 3 steps.
    let mut g = with("", "  update() { if (game.steps <= 2) for (let i = 0; i < 3; i++) this.sound(\"bounce\"); }");
    assert_eq!(told(&mut g, 3), ["1 +1 audio/bounce.wav", "1 +2 audio/bounce.wav", "1 +3 audio/bounce.wav", "2 +4 audio/bounce.wav", "2 -1 0", "2 +5 audio/bounce.wav", "2 -2 0", "2 +6 audio/bounce.wav"]);
    // Those of one step that have to make room never begin.
    let mut g = with("", "  start() { for (let i = 0; i < 6; i++) this.sound(\"bounce\"); this.sound(\"hum\"); }");
    assert_eq!(told(&mut g, 1), ["1 +3 audio/bounce.wav", "1 +4 audio/bounce.wav", "1 +5 audio/bounce.wav", "1 +6 audio/bounce.wav", "1 +7 audio/hum.ogg"]);
    // Every 4th step there is room for the same file, but never for more than 32 with the music, which stays.
    let mut g = with("  start() { sounds.music(\"fight\"); }", "  update() { if (game.steps % 4 === 0) this.sound(\"hum\", { loop: true }); }");
    let all = told(&mut g, 4 * 33);
    assert!(all.iter().filter(|a| a.contains('+')).count() == 34 && all[0] == "1 +1 music/fight.mp3", "{all:?}");
    assert_eq!(all.iter().filter(|a| a.contains('-')).collect::<Vec<_>>(), ["128 -2 0", "132 -3 0"]);
}

#[test]
fn a_loop_ends_with_its_clip_and_a_short_one_does_not() {
    let mut g = with(r#"  update() { if (game.steps === 5) this.ball.remove(); }"#, r#"  start() { this.sound("hum", { loop: true }); this.sound("hum"); }
  onRemove() { this.sound("bounce"); this.sound("tick", { loop: true }); }"#);
    assert_eq!(told(&mut g, 9), ["1 +1 audio/hum.ogg", "1 +2 audio/hum.ogg", "5 -1 0", "5 +3 audio/bounce.wav"]);
    // So it is when another scene opens, also for the scene's own.
    let mut g = with("  start() { this.sound(\"bounce\", { loop: true }); }\n  update() { if (game.steps === 3) this.goto(\"other\"); }", "  start() { this.sound(\"hum\", { loop: true }); }");
    let mut all = told(&mut g, 9);
    all[2..].sort();
    assert_eq!(all, ["1 +1 audio/bounce.wav", "1 +2 audio/hum.ogg", "3 -1 0", "3 -2 0"]);
}

#[test]
fn one_piece_of_music_at_a_time() {
    let mut g = with(r#"  update() {
    const s = game.steps;
    if (s === 1) this.tune = sounds.music("fight", { loop: true, volume: 0.5 });
    if (s === 2) { sounds.music("theme", { fade: 1 }); console.log(this.tune.playing); }
    if (s === 3) { this.sound("bounce"); sounds.musicVolume = 0.5; }
    if (s === 4) { sounds.volume = 0.5; console.log(sounds.volume, sounds.musicVolume); }
    if (s === 5) console.log(sounds.music(null, { fade: 2 }));
    if (s === 6) { sounds.music("fight"); this.goto("other"); }
    if (s === 7) throw "not here any more";
  }"#, "");
    // The short theme of audio/ is the one that is meant. The music goes on in the next scene, as loud as was said.
    let out = well(&mut g, 5);
    assert_eq!(lines(&out), ["false", "0.5 0.5", "null"]);
    let all: Vec<String> = heard(&out).iter().map(|s| match s { Sound::Start { path, volume, repeat, music, .. } => format!("{path} {volume} {repeat} {music}"), Sound::Volume { number, volume } => format!("{number} {volume}"), Sound::End { number, fade } => format!("end {number} {fade}") }).collect();
    assert_eq!(all, ["music/fight.mp3 0.5 true true", "audio/theme.wav 1 false true", "end 1 1", "audio/bounce.wav 1 false false", "2 0.5", "2 0.25", "3 0.5", "end 2 2"]);
    let all = heard(&well(&mut g, 60));
    assert!(matches!(&all[..], [Sound::Start { path, volume: 0.25, music: true, .. }] if path == "music/fight.mp3"), "{all:?}");
    // All of it.
    let mut g = with("  start() { sounds.music(\"fight\"); this.sound(\"hum\"); }\n  update() { if (game.steps === 2) sounds.stop(); }", "");
    assert_eq!(told(&mut g, 3), ["1 +1 music/fight.mp3", "1 +2 audio/hum.ogg", "2 -1 0", "2 -2 0"]);
}

#[test]
fn frames_and_buttons_ask_too() {
    let ball = calling(calling(plain(6), 3, Action::Sound("steps/gravel-1".into())), 5, Action::Sound("bonce".into()));
    let mut g = game(&[("scenes/main", holding(&[on("Ball")])), ("Ball", ball)], &FILES);
    let out = steps(&mut g, 12);
    let all = heard(&out);
    assert!(all.len() == 2 && all.iter().all(|s| matches!(s, Sound::Start { path, volume: 1.0, pan: 0.0, speed: 1.0, repeat: false, .. } if path == "audio/steps/gravel-1.wav")), "{all:?}");
    // Told once.
    assert_eq!(troubles(&out), [":0:0 There is no sound bonce in audio/ or music/. Did you mean bounce?"]);
    // What a scene may need is known before.
    assert_eq!(g.soon(), ["audio/steps/gravel-1.wav"]);
    let mut button = on("Ball");
    button.press = Some(Action::Sound("bounce".into()));
    let mut g = game(&[("scenes/main", holding(&[button]))], &FILES[..1].iter().copied().collect::<Vec<_>>());
    assert_eq!(g.soon(), ["audio/bounce.wav"]);
    for down in [false, true, false] { assert!(heard(&g.step(mouse(down))).is_empty() || !down); }
}

#[test]
fn what_the_code_names_is_known_before() {
    let mut g = with("  // It isn't loud.\n  start() { sounds.music('fight'); this.add(\"Late\"); }", "  hit() { this.sound(random.pick([\"bounce\", `tick`])); }");
    assert_eq!(g.soon(), ["audio/bounce.wav", "audio/tick.wav", "music/fight.mp3"]);
}

#[test]
fn mistakes_are_said() {
    for (call, says) in [
        ("this.sound(\"bonce\")", "There is no sound bonce in audio/ or music/. Did you mean bounce?"),
        ("this.sound(\"audio/bounce.wav\")", "There is no sound audio/bounce.wav in audio/ or music/. Write only \"bounce\"."),
        ("this.sound(\"gravel-1\")", "There is no sound gravel-1 in audio/ or music/."),
        ("this.sound(3)", "sound takes the name of a sound in audio/ or music/, not 3."),
        ("this.sound(\"hum\", 0.5)", "sound takes { volume, pan, speed, loop } after the name, not 0.5."),
        ("this.sound(\"hum\", { fade: 1 })", "sound does not take fade. It takes volume, pan, speed, loop."),
        ("this.sound(\"hum\", { volume: \"loud\" })", "volume takes a number, not \"loud\"."),
        ("this.sound(\"hum\", { pan: \"left\" })", "pan takes a number, not \"left\"."),
        ("this.sound(\"hum\", { speed: 0 })", "speed takes a number above 0, such as 1.2, not 0."),
        ("this.sound(\"hum\", { loop: 1 })", "loop takes true or false, not 1."),
        ("this.sound(\"hum\").stop(-1)", "stop takes seconds, such as 0.5, not -1."),
        ("this.sound(\"hum\").to({ x: 1 }, 1)", "to cannot move x of a sound. It moves volume."),
        ("sounds.music(\"fihgt\", { fade: 1 })", "There is no sound fihgt in audio/ or music/. Did you mean fight?"),
        ("sounds.volume = NaN", "volume takes a number, not NaN."),
    ] {
        let mut g = with("", &format!("  start() {{\n    {call};\n  }}"));
        let all = troubles(&steps(&mut g, 2));
        assert!(all.len() == 1 && all[0].starts_with("library/Ball.ts:4:") && all[0].ends_with(&format!(" {says}")), "{call}: {all:?}");
    }
    // The music that plays is not given up for one that does not exist.
    let mut g = with("  start() { sounds.music(\"fight\"); }\n  update() { if (game.steps === 2) sounds.music(\"none\"); }", "");
    assert_eq!(heard(&steps(&mut g, 4)).len(), 1);
}

#[test]
fn a_volume_moves_and_a_place_is_heard() {
    let mut g = with("", r#"  start() {
    this.x = 75;
    this.hum = this.sound("hum", { loop: true, pan: "place" });
    this.x = 0;
    this.hum.to({ volume: 0 }, 0.1, { ease: "linear" }).then((there) => console.log(there, game.steps, this.hum.volume));
  }"#);
    let out = well(&mut g, 10);
    let all = heard(&out);
    assert!(matches!(all[0], Sound::Start { pan, .. } if (pan - 0.5).abs() < 1e-6), "{all:?}");
    let volumes: Vec<f32> = all.iter().filter_map(|s| match s { Sound::Start { volume, .. } | Sound::Volume { volume, .. } => Some((volume * 6.0).round()), _ => None }).collect();
    assert_eq!(volumes, [5.0, 4.0, 3.0, 2.0, 1.0, 0.0]);
    assert_eq!(lines(&out), ["true 6 0"]);
}

#[test]
fn it_begins_in_the_step_that_was_waited_for() {
    let mut g = with("", "  async start() { await this.wait(0.05); this.sound(\"bounce\"); }");
    assert_eq!(told(&mut g, 6), ["3 +1 audio/bounce.wav"]);
}

/// A file with silence.
fn wav(samples: u32) -> Vec<u8> {
    let mut out = b"RIFF".to_vec();
    let bytes = samples * 2;
    out.extend((bytes + 36).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    for n in [8000u32, 16000] { out.extend(n.to_le_bytes()); }
    out.extend(b"\x02\0\x10\0data");
    out.extend(bytes.to_le_bytes());
    out.resize(out.len() + bytes as usize, 0);
    out
}

#[test]
fn sounds_vary_the_same_each_time_and_leave_chance_alone() {
    let dir = std::env::temp_dir().join(format!("strobe-vary-{}", std::process::id()));
    for folder in ["audio", "scenes"] { fs::create_dir_all(dir.join(folder)).unwrap(); }
    fs::write(dir.join("strobe.yaml"), "strobe: 1\nname: Test\n").unwrap();
    fs::write(dir.join("audio/step.wav"), wav(8000)).unwrap();
    fs::write(dir.join("audio/step.wav.yaml"), "strobe: 1\nend: 0.5\npitch: 12\nvary: 0.4\n").unwrap();
    fs::write(dir.join("scenes/main.scene.json"), holding(&[]).to_text()).unwrap();
    let project = Project::open(dir.to_str().unwrap()).unwrap();
    let run = |sound: &str| {
        let code = "import { Scene, random, game } from \"strobe\";\nexport default class Main extends Scene {\n  update() {\n    if (game.steps % 30 === 1) { this.s = SOUND; this.at = game.steps; }\n    if (this.s && !this.s.playing) { console.log(\"long\", game.steps - this.at); this.s = null; }\n    console.log(random());\n  }\n}\n";
        fs::write(dir.join("scenes/main.ts"), code.replace("SOUND", sound)).unwrap();
        let mut g = open_project(&project, MAIN).unwrap();
        let out = well(&mut g, 300);
        let (long, chance): (Vec<String>, Vec<String>) = lines(&out).into_iter().map(str::to_owned).partition(|l| l.starts_with("long"));
        (heard(&out), long, chance)
    };
    let (one, two, off) = (run("this.sound(\"step\")"), run("this.sound(\"step\")"), run("null"));
    assert_eq!(one, two);
    assert_eq!((one.0.len(), off.0.len()), (10, 0));
    assert_eq!(one.2, off.2);
    // Half a second at twice the speed is 15 steps, and at most 0.4 more or less.
    let mut long: Vec<u32> = one.1.iter().map(|l| l[5..].parse().unwrap()).collect();
    assert!(long.iter().all(|n| (10..=26).contains(n)), "{long:?}");
    long.sort();
    long.dedup();
    assert!(long.len() > 3, "{long:?}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn one_that_the_timeline_takes_away_is_silent() {
    // Taken away by the timeline, not by code. When it comes back it is a new one.
    let ball = [on("Ball")];
    let mut g = game(&[("scenes/main", timeline(12, 60.0, &[(1, &ball), (7, &[])])), ("Ball", plain(1))], &[("library/Ball.ts", &class("Ball", "  start() { this.sound(\"hum\", { loop: true }); }")), FILES[1]]);
    assert_eq!(told(&mut g, 13), ["1 +1 audio/hum.ogg", "6 -1 0", "12 +2 audio/hum.ogg"]);
}
