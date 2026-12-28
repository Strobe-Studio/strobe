//! Maps in a game: asking, places, what stands on them and how it walks.
mod common;
use common::*;
use serde_json::{Value, json};
use strobe_game::quick::Game;
use strobe_game::{Finger, From, How, Id, Input, Prop};
use strobe_player::{Action, Kind, Painter, Scene, Shape};

const HILL: &str = include_str!("../../../examples/first-bounce/levels/hill.map.yaml");
const TILES: &str = include_str!("../../../examples/first-bounce/levels/meadow.tiles.csv");
const SQUARE: &str = "kind: square, size: [64, 32], up: 16";

/// The box that shows the hill.
fn ground() -> Shape { Shape { src: Some("levels/hill.map.yaml".into()), name: Some("ground".into()), ..Shape::new("ground", Kind::Map, 100.0, 50.0, 800.0, 400.0) } }
fn hero() -> Scene { Scene { size: [32.0, 48.0], ..plain(6) } }
fn coin() -> Scene { with_settings(Scene { size: [24.0, 24.0], ..plain(1) }, json!([{ "name": "worth", "type": "number", "value": 1 }])) }
fn stage(shapes: &[Shape]) -> Scene { Scene { size: [1000.0, 600.0], ..holding(shapes) } }

/// A game with this map in the scene, and with this code for the scene and the hero.
fn on_map(map: &str, shapes: &[Shape], main: &str, own: &str) -> Game {
    // The files of the example end in .yaml, those in memory in .json.
    let (map, main, own) = (&map.replace(".clip.yaml", ".clip.json"), scene_class(main), class("Hero", own));
    game(&[("scenes/main", stage(shapes)), ("Hero", hero()), ("Coin", coin()), ("Block", plain(1))], &[("levels/hill.map.yaml", map), ("levels/meadow.tiles.csv", TILES), ("scenes/main.ts", &main), ("library/Hero.ts", &own)])
}
/// What a scene that looks at the hill prints in its first step.
fn says(shape: Shape, map: &str, body: &str) -> Vec<String> {
    let mut g = on_map(map, &[shape], &format!("  start() {{ const m = this.ground; {body} }}"), "");
    lines(&well(&mut g, 1)).into_iter().map(str::to_owned).collect()
}
/// The same with one value.
#[track_caller]
fn is(what: &str, want: Value) {
    let said = says(ground(), HILL, &format!("console.log(JSON.stringify({what}) ?? \"undefined\");"));
    assert_eq!(serde_json::from_str::<Value>(&said[0]).unwrap(), want, "{what}");
}
fn at(g: &mut Game, id: Id) -> [f64; 2] { let w = g.world(); [w.get(id, Prop::Col), w.get(id, Prop::Row)] }
/// The hero that the map's object made.
fn walker(g: &mut Game) -> Id { let m = child(g, "ground"); g.world().child(m, "start").unwrap() }

#[test]
fn a_map_answers() {
    is("[m.cols, m.rows, m.name, m.data, m.w, m.x, m.alpha, m.visible]", json!([8, 5, "Hill", {}, 800, 500, 1, true]));
    is("[m.tile(0, 0), m.tile(1, 0), m.tile(6, 0), m.tile(7, 3), m.tile(0, 0, 'ground'), m.tile(1, 0, 'things'), m.tile(0, 0, 'Things')]", json!(["tree", "grass", "water", "rock", "grass", null, "tree"]));
    // A wide tile is on every cell it covers. A place between two cells is on the nearer one.
    is("[m.tile(0, 3), m.tile(2, 4), m.tile(3, 4), m.tile(2.4, 3.6), m.tile(-0.4, 0)]", json!(["house", "house", "road", "house", "tree"]));
    is("m.about(6, 0)", json!({ "tile": "water", "letter": "w", "show": "library/tiles/Water.clip.yaml", "covers": null, "high": null, "slope": null, "set": "tone=#4aa8d8", "walk": false, "cost": null }));
    is("[m.about(1, 0).cost, m.about(0, 0).walk, m.about(0, 0, 'ground').walk, Object.isFrozen(m.about(1, 0)), m.about(1, 0) === m.about(2, 0)]", json!([1, false, true, true, true]));
    is("[m.is('walk', 1, 0), m.is('walk', 0, 0), m.is('walk', 6, 0), m.is('walk', 2, 4), m.is('cost', 1, 0)]", json!([true, false, false, false, false]));
    is("[m.height(4, 2), m.height(3, 1), m.height(0, 0), m.height(4.4, 1.6)]", json!([2, 1, 0, 2]));
    is("[m.find('road'), m.find('house'), m.find('ramp-north')]", json!([[[0, 2], [1, 2], [2, 2], [3, 2], [3, 3], [3, 4]], [[0, 3], [1, 3], [2, 3], [0, 4], [1, 4], [2, 4]], []]));
    is("m.places().map((p) => p.id)", json!(["way-in", "trap", "way-in-2"]));
    is("m.places('start').map((p) => [p.col, p.row, p.data.side])", json!([[3, 3, "player"], [6, 4, "enemy"]]));
    is("[m.places('danger')[0], Object.isFrozen(m.places()[0].data), m.places('nobody')]", json!([{ "id": "trap", "name": "trap", "kind": "danger", "col": 5, "row": 2, "covers": [2, 1], "data": { "damage": 10, "stops": "coin-1" } }, true, []]));
    is("[m.objects().map((o) => o.name), m.objects('Coin').length, m.object('coin-1').worth, m.object('coin-1').col, m.object('trap'), m.object('nobody')]", json!([["start", "coin-1"], 1, 5, 4.5, null, null]));
    is("[m.start.parent === m, m.start.scene === this, this.all('Hero').length, m['coin-1'] === m.object('coin-1')]", json!([true, true, 1, true]));
}

#[test]
fn outside_there_is_nothing() {
    for at in ["-1, 0", "0, -1", "8, 0", "0, 5", "-0.6, 0", "1e9, -1e300"] {
        is(&format!("[m.tile({at}), m.about({at}), m.height({at}), m.is('walk', {at}), m.tile({at}, 'ground')]"), json!([null, null, null, false, null]));
    }
    is("[m.toTile(-500, 0), m.toPlace(-500, 0), m.toTile(1e30, 0)]", json!([null, null, null]));
    // Where it is on the screen can be said all the same.
    is("m.toScene(-3, 20).x < m.toScene(-2, 20).x", json!(true));
}

#[test]
fn slopes_have_heights_between() {
    let ramp = HILL.replace("g: grass, w: water, r: road}", "g: grass, w: water, r: road, n: ramp-north}").replace("      gggrgggg\n      gggrgggg\n", "      gggrnggg\n      gggrgggg\n").replace("  00011100\n  00000000", "  00011100\n  00000000");
    let said = says(ground(), &ramp, "console.log([m.height(4, 2.5), m.height(4, 3), m.height(4, 3.25), m.height(4, 3.6)].join());");
    // The ramp lies on a cell that is 1 high, and goes up to the 2 of the one behind it.
    assert_eq!(said, ["2,1.5,1.25,0"]);
}

/// Shows the map from nearer, at another place and turned.
fn odd() -> Shape { Shape { look: Some([1.5, 3.25]), zoom: 1.7, rot: 20.0, w: 500.0, ..ground() } }

#[test]
fn places_lead_to_the_scene_and_back() {
    let steep = HILL.replace("  00011100\n  00012100\n  00011100\n", "  00011100\n  00013100\n  00012100\n").replace("r: road}", "r: road, n: ramp-north}").replace("      gggrgggg\n      gggrgggg\n", "      ngnrgggn\n      gggrgggg\n");
    for view in ["kind: iso, size: [64, 32], up: 16", SQUARE] {
        for shape in [ground(), odd()] {
            // A cell that is hidden behind a higher one leads to that one. Those that come back are counted.
            let said = says(shape, &steep.replace("kind: iso, size: [64, 32], up: 16", view), r#"
  let same = 0, near = 0, others = [];
  for (let r = 0; r < m.rows; r++) for (let c = 0; c < m.cols; c++) {
    const p = m.toScene(c, r), t = m.toTile(p.x, p.y), q = m.toPlace(p.x, p.y);
    if (t.col === c && t.row === r) { same++; if (Math.hypot(q.col - c, q.row - r) < 0.001) near++; }
    else others.push(`${c},${r}:${t.col},${t.row}`);
  }
  console.log(same, near, others.join(" "));
  const a = m.toScene(2, 1, 0), b = m.toScene(2, 1, 2);
  console.log(Math.hypot(a.x - b.x, a.y - b.y).toFixed(2), m.toScene(4, 2).y === m.toScene(4, 2, 3).y);"#);
            let up = |zoom: f32| format!("{:.2} true", 32.0 * zoom);
            assert!(said[1] == up(1.0) || said[1] == up(1.7), "{said:?}");
            let parts: Vec<&str> = said[0].splitn(3, ' ').collect();
            // Whoever is behind is seen through the side or the top of the high ones.
            assert_eq!(parts[0], parts[1], "{view} {said:?}");
            for o in parts[2].split_whitespace() {
                let (from, to) = o.split_once(':').unwrap();
                let n = |s: &str| s.split(',').map(|n| n.parse::<i32>().unwrap()).collect::<Vec<_>>();
                assert!(n(to)[0] >= n(from)[0] && n(to)[1] >= n(from)[1] && to != from, "{view} {o}");
            }
            assert!(parts[0].parse::<u32>().unwrap() >= 28, "{view} {said:?}");
        }
    }
}

#[test]
fn a_place_has_fractions() {
    for map in [HILL.to_owned(), HILL.replace("kind: iso, size: [64, 32], up: 16", SQUARE)] {
        let said = says(odd(), &map, "for (const [c, r] of [[0.3, 1.8], [4.2, 1.9], [6.4, 0.1]]) { const p = m.toScene(c, r), q = m.toPlace(p.x, p.y); console.log(q.col.toFixed(3), q.row.toFixed(3)); }");
        assert_eq!(said, ["0.300 1.800", "4.200 1.900", "6.400 0.100"]);
    }
}

#[test]
fn objects_are_clips_and_keep_their_data() {
    let map = HILL.replace("  start: {clip: library/Hero.clip.yaml, at: [1, 2]}", "  h1: {clip: library/Hero.clip.json, name: door1, at: [1, 2], high: 0.5, data: {key: red, to: \"@coin-1\", locks: 2, shut: true}}").replace("Coin.clip.yaml", "Coin.clip.json");
    let main = "  start() { console.log('scene', this.scene.ground.door1.open()); }";
    let mut g = game_with(&map, main, "  start(data) { console.log(this.name, JSON.stringify(data), this.col, this.row, this.high); }\n  open() { return `open ${this.col}`; }");
    assert_eq!(lines(&well(&mut g, 2)), ["scene open 1", r#"door1 {"key":"red","to":"coin-1","locks":2,"shut":true} 1 2 0.5"#]);
}
fn game_with(map: &str, main: &str, own: &str) -> Game { on_map(map, &[ground()], main, own) }

#[test]
fn what_stands_on_a_map_has_a_column_and_a_row() {
    let mut g = game_with(HILL, r#"  start() {
    const m = this.ground, h = m.start;
    const y = h.y;
    h.col = 4; h.row = 2; h.high = 1;
    const p = h.toScene(16, 48), q = m.toScene(4, 2, 3);
    console.log(Math.abs(p.x - q.x) < 0.01, Math.abs(p.y - q.y) < 0.01, Math.abs(h.y - y) < 0.01, h.w);
    h.scale = 2;
    const big = h.toScene(16, 48);
    console.log(Math.abs(big.x - q.x) < 0.01, Math.abs(big.y - q.y) < 0.01, h.w);
    for (const f of [() => { h.x = 3; }, () => { h.y = 3; }, () => { h.depth = 1; }, () => { h.col = NaN; }, () => { h.col = "a"; }, () => { h.walking = true; }, () => { h.facing = "up"; }]) try { f(); console.log("no error"); } catch (e) { console.log(e.message); }
    const c = m.add("Coin", { col: 2, row: 1.5, name: "second", set: { worth: 9 } });
    console.log(c.col, c.row, c.worth, c.parent === m, m.second === c, m.all("Coin").length, m.objects("Coin").length);
    h.facing = "west";
    console.log(h.facing, h.walking);
  }"#, "");
    assert_eq!(lines(&well(&mut g, 2)), ["true true true 32", "true true 64",
        "The start stands on a map. Set col and row.", "The start stands on a map. Set col and row.", "The start stands on a map, where its place says what is in front.",
        "col became NaN in scenes/main.ts:12.", "col takes a number, not \"a\".", "walking only tells. Use walk and halt.", "facing takes north, north-east, east, south-east, south, south-west, west, north-west, not \"up\".",
        "2 1.5 9 true true 2 1", "west false"]);
    // On its way over time, as any other number.
    let mut g = game_with(HILL, "  async start() { console.log(await this.ground.start.to({ col: 3 }, 0.5, { ease: 'linear' })); }", "");
    well(&mut g, 15);
    let id = walker(&mut g);
    assert_eq!(at(&mut g, id), [2.0, 2.0]);
    assert_eq!(lines(&well(&mut g, 16)), ["true"]);
}

#[test]
fn clips_join_a_map_and_leave_it() {
    let one = Shape { y: 300.0, w: 32.0, h: 48.0, ..named("Hero", "hero", 700.0) };
    let zoomed = Shape { zoom: 2.0, ..ground() };
    let mut g = on_map(&HILL.replace(".clip.yaml", ".clip.json"), &[zoomed, one], r#"  start() {
    const m = this.ground, h = this.hero;
    console.log("col" in h, h.parent === this);
    h.play(3);
    m.stand(h, 4, 2);
    console.log(this.hero === h, m.hero === h, h.parent === m, h.col, h.row, h.lives, h.frame, this.all("Hero").length);
    const before = h.toScene(16, 24);
    m.leave(h);
    const after = h.toScene(16, 24);
    console.log(Math.hypot(before.x - after.x, before.y - after.y) < 0.01, h.parent === this, this.hero === h, m.hero === h, "col" in h, h.x === after.x);
    h.x = 5;
    m.stand(h, 1, 1);
    m.stand(h, 2, 1);
    console.log(h.col, h.row);
  }"#, "  lives = 3;\n  start() { console.log('hero starts'); }\n  onRemove() { console.log('gone'); }");
    // The hero that the map brings starts as well.
    assert_eq!(lines(&well(&mut g, 3)), ["false true", "true true true 4 2 3 3 2", "true true true false false true", "2 1", "hero starts", "hero starts"]);
    // The timeline does not bring another one.
    let id = child(&mut g, "hero");
    g.world().play(0, From::Frame(1), How::default()).unwrap();
    well(&mut g, 2);
    assert_eq!((child(&mut g, "hero"), g.world().all(0, Some(&path("Hero"))).len()), (id, 2));
    g.world().remove(id).unwrap();
    assert_eq!(g.world().child(0, "hero"), None);
    assert_eq!(lines(&well(&mut g, 1)), ["gone"]);
}

/// Along the road and up, and what the hero tells of it.
const TELLS: &str = "  onStep(col, row) { console.log(`${col},${row} ${this.facing}`); }\n  onArrive() { console.log('there', this.walking, this.col, this.row); }";

#[test]
fn a_walk_goes_from_tile_to_tile() {
    let main = "  start() { this.go(); }\n  async go() {\n    const m = this.ground;\n    m.start.on('arrive', () => console.log('heard'));\n    const walk = m.start.walk(m, [[1, 2], [2, 2], [3, 2], [3, 3], [3, 4]], { speed: 3 });\n    console.log(m.start.facing, m.start.walking);\n    console.log('waited', await walk);\n  }";
    let mut g = game_with(HILL, main, TELLS);
    assert_eq!(lines(&well(&mut g, 1)), ["east true"]);
    let id = walker(&mut g);
    // A third of a second for each of the four tiles. It goes up a step on the way.
    well(&mut g, 10);
    let [c, r] = at(&mut g, id);
    assert!((c - 1.5).abs() < 1e-9 && r == 2.0);
    assert_eq!(lines(&well(&mut g, 69)), ["2,2 east", "3,2 south", "3,3 south"]);
    assert_eq!(lines(&well(&mut g, 1)), ["3,4 south", "there false 3 4", "heard", "waited true"]);
    assert_eq!(lines(&well(&mut g, 60)), [""; 0]);
    // As it is seen: the foot is on the ground, also where that is high.
    let mut g = game_with(HILL, "  start() { const m = this.ground; m.start.walk(m, [[2, 2], [3, 2], [4, 2]], { speed: 6 }); }", "");
    well(&mut g, 31);
    let id = walker(&mut g);
    let (m, w) = (child(&mut g, "ground"), g.world());
    // 4, 2 is the middle of nothing special: the box looks at 3.5, 2, and the ground is 2 steps of 16 high there.
    assert_eq!(w.to_scene(id, [16.0, 48.0]), [500.0 + 16.0, 250.0 + 8.0 - 32.0]);
    assert_eq!(w.get(m, Prop::Walking), 0.0);
}

#[test]
fn across_and_fast() {
    // A step across is longer. Several tiles in one step are told one by one, when it looks to the last already.
    let main = |way: &str, speed: f64| format!("  start() {{ const m = this.ground; m.start.walk(m, {way}, {{ speed: {speed} }}); }}");
    let mut g = game_with(HILL, &main("[[2, 1], [1, 0], [0, 1], [1, 2], [1, 2]]", 2.0), TELLS);
    let said = well(&mut g, 200);
    assert_eq!(lines(&said), ["2,1 north-west", "1,0 south-west", "0,1 south-east", "1,2 south-east", "there false 1 2"]);
    let mut g = game_with(HILL, &main("[[2, 2], [3, 2], [3, 1], [3, 0], [2, 0]]", 300.0), TELLS);
    assert_eq!(lines(&well(&mut g, 2)), ["2,2 west", "3,2 west", "3,1 west", "3,0 west", "2,0 west", "there false 2 0"]);
    // No tiles: it is there already.
    let mut g = game_with(HILL, &main("[]", 3.0), TELLS);
    assert_eq!(lines(&well(&mut g, 3)), ["there false 1 2"]);
}

#[test]
fn a_new_way_takes_over() {
    let main = "  start() { const m = this.ground; m.start.walk(m, [[2, 2], [3, 2], [4, 2]]).then((v) => console.log('first', v)); }\n  turn() { const m = this.ground; m.start.walk(m, [[1, 2], [1, 1]]).then((v) => console.log('second', v)); }\n  update() { if (keys.hit('a')) this.turn(); if (keys.hit('b')) this.ground.start.halt(); if (keys.hit('c')) this.ground.start.halt(true); }";
    let make = || {
        let code = format!("import {{ Scene, keys }} from \"strobe\";\nexport default class Main extends Scene {{\n{main}\n}}\n");
        let map = HILL.replace(".clip.yaml", ".clip.json");
        game(&[("scenes/main", stage(&[ground()])), ("Hero", hero()), ("Coin", coin())], &[("levels/hill.map.yaml", &map), ("levels/meadow.tiles.csv", TILES), ("scenes/main.ts", &code), ("library/Hero.ts", &class("Hero", TELLS))])
    };
    let key = |k: &str| Input { keys_down: vec![strobe_game::Key::parse(k).unwrap()], ..Default::default() };
    // From where it stands, halfway to 2, 2, back to the middle it came from.
    let mut g = make();
    well(&mut g, 11);
    let out = g.step(key("a"));
    assert_eq!(lines(&out), ["first false"]);
    let id = walker(&mut g);
    let from = at(&mut g, id)[0];
    assert!((from - 1.55).abs() < 1e-9, "{from}");
    // It was on 2, 2 already, by a little. 1.55 tiles are 31 steps.
    assert_eq!(lines(&well(&mut g, 30)), ["1,2 north"]);
    assert_eq!(lines(&well(&mut g, 1)), ["1,1 north", "there false 1 1", "second true"]);
    // It halts in the middle of the next tile, or at once, and does not arrive.
    let mut g = make();
    well(&mut g, 11);
    assert_eq!(lines(&g.step(key("b"))), [""; 0]);
    assert_eq!(lines(&well(&mut g, 60)), ["2,2 east", "first false"]);
    let id = walker(&mut g);
    assert_eq!(at(&mut g, id), [2.0, 2.0]);
    let mut g = make();
    well(&mut g, 11);
    assert_eq!(lines(&g.step(key("c"))), ["first false"]);
    let id = walker(&mut g);
    let was = at(&mut g, id);
    assert_eq!(lines(&well(&mut g, 60)), [""; 0]);
    assert_eq!(at(&mut g, id), was);
}

#[test]
fn who_goes_on_the_way_never_arrives() {
    let mut g = game_with(HILL, "  async start() { const m = this.ground, h = m.start; this.wait(0.5).then(() => { h.remove(); console.log('removed', h.col.toFixed(2), h.walking); }); console.log('waited', await h.walk(m, [[2, 2], [3, 2]])); }", TELLS);
    assert_eq!(lines(&well(&mut g, 120)), ["2,2 east", "removed 2.45 true"]);
    // Neither does one whose map goes, and one that leaves the map is told that it did not get there.
    let mut g = game_with(HILL, "  start() { const m = this.ground, h = m.start; this.wait(0.1).then(() => m.leave(h)); h.walk(m, [[2, 2], [3, 2]]).then((v) => console.log('waited', v)); }", TELLS);
    assert_eq!(lines(&well(&mut g, 120)), ["waited false"]);
    let mut g = game_with(HILL, "  start() { const m = this.ground, h = m.start; this.wait(0.1).then(() => { m.remove(); console.log(m.cols, m.tile(1, 1), m.is('walk', 1, 1), m.objects().length, m.toTile(500, 250)); }); h.walk(m, [[2, 2], [3, 2]]).then((v) => console.log('waited', v)); }", TELLS);
    assert_eq!(lines(&well(&mut g, 120)), ["8 null false 0 null"]);
    // Paused, it stands.
    let mut g = game_with(HILL, "  start() { const m = this.ground; m.start.walk(m, [[2, 2], [3, 2]]); }", "");
    well(&mut g, 5);
    let id = walker(&mut g);
    g.world().pause(true);
    let was = at(&mut g, id);
    well(&mut g, 5);
    assert_eq!(at(&mut g, id), was);
}

#[test]
fn the_view_changes_nothing() {
    let main = "  start() { this.go(); }\n  async go() { const m = this.ground, h = m.start; await h.walk(m, [[2, 2], [3, 1], [4, 1], [4, 2]], { speed: 2.3 }); const c = m.add('Coin', { col: h.col, row: h.row - 1 }); await h.walk(m, m.find('road')); c.col = h.col; }";
    let mut games = [HILL.to_owned(), HILL.replace("kind: iso, size: [64, 32], up: 16", SQUARE)].map(|m| game_with(&m, main, ""));
    let mut screens = [vec![], vec![]];
    for _ in 0..600 {
        let all = [0, 1].map(|i| {
            let g = &mut games[i];
            let out = well(g, 1);
            let m = child(g, "ground");
            let w = g.world();
            screens[i].push(w.children(m).iter().map(|c| w.get(*c, Prop::X).to_bits()).collect::<Vec<_>>());
            (out, w.children(m).iter().map(|c| [Prop::Col, Prop::Row, Prop::High, Prop::Facing, Prop::Walking].map(|p| w.get(*c, p).to_bits())).collect::<Vec<_>>())
        });
        assert_eq!(all[0], all[1]);
    }
    assert!(screens[0] != screens[1]);
}

fn finger(x: f32, y: f32, down: bool) -> Input { Input { fingers: vec![Finger { x, y, down, here: true, ..Default::default() }], ..Default::default() } }
fn press(g: &mut Game, [x, y]: [f32; 2]) -> Vec<String> { [false, true, false].into_iter().flat_map(|d| g.step(finger(x, y, d))).collect::<Vec<_>>().iter().filter_map(|o| if let strobe_game::quick::Out::Line { at, .. } = o { Some(at.says.clone()) } else { None }).collect() }

#[test]
fn a_press_reaches_who_stands_on_a_map() {
    for shape in [ground(), Shape { look: Some([3.0, 2.0]), ..odd() }, Shape { zoom: 2.5, ..ground() }] {
        // One is a button by its label, the other because code listens. The map hears what is beside them.
        let body = Shape { x: 0.0, y: 0.0, w: 32.0, h: 48.0, press: Some(Action::Call("pressed".into())), ..named("Button", "button", 0.0) };
        let hero = Scene { size: [32.0, 48.0], ..holding(&[body]) };
        let button = Scene { size: [32.0, 48.0], ..labelled(plain(1), &[(1, "up")]) };
        let map = HILL.replace(".clip.yaml", ".clip.json");
        let (main, own) = (scene_class("  start() { const m = this.ground; m.on('press', () => { const t = m.toTile(pointer.x, pointer.y); console.log('map', t.col, t.row); }); m.object('coin-1').on('press', (p) => console.log('coin', p.x.toFixed(1), p.y.toFixed(1))); }").replace("{ Scene }", "{ Scene, pointer }"), class("Hero", "  pressed() { console.log('hero', this.col); }"));
        let mut g = game(&[("scenes/main", stage(&[shape])), ("Hero", hero), ("Coin", coin()), ("Button", button)], &[("levels/hill.map.yaml", &map), ("levels/meadow.tiles.csv", TILES), ("scenes/main.ts", &main), ("library/Hero.ts", &own)]);
        well(&mut g, 1);
        let (id, m) = (walker(&mut g), child(&mut g, "ground"));
        let coin = g.world().child(m, "coin-1").unwrap();
        let p = g.world().to_scene(id, [16.0, 24.0]);
        assert_eq!(press(&mut g, p), ["hero 1"]);
        // The way that a play script takes.
        let own = g.world().aim(coin).unwrap();
        let p = g.world().to_scene(coin, own);
        assert_eq!(press(&mut g, p), [format!("coin {:.1} {:.1}", own[0], own[1])]);
        // It is cut off at the edge of the box.
        g.world().set(id, Prop::Col, -40.0).unwrap();
        let p = g.world().to_scene(id, [16.0, 24.0]);
        assert_eq!(press(&mut g, p), [""; 0]);
        g.world().set(id, Prop::Col, 4.4).unwrap();
        g.world().set(id, Prop::Row, 1.4).unwrap();
        let p = g.world().to_scene(id, [16.0, 40.0]);
        assert_eq!(press(&mut g, p), ["coin".to_owned() + &format!(" {}", { let [x, y] = g.world().from_scene(coin, p); format!("{x:.1} {y:.1}") })]);
    }
    let main = "  start() { const m = this.ground; m.on('press', (p) => { const at = m.toTile(p.x + 100, p.y + 50); console.log(at.col, at.row); }); }";
    let mut g = game_with(HILL, main, "");
    well(&mut g, 1);
    assert_eq!(press(&mut g, [500.0, 260.0]), ["4 3"]);
}

fn painted(g: &mut Game) -> Painter { let mut p = Painter::new(); g.world().paint(&mut p, 1000.0, 600.0); p.finish(); p }

#[test]
fn a_game_draws_the_map_as_a_film_does() {
    // Also an object that takes several cells, on a step of its own, and one that is off a whole cell.
    let map = HILL.replace(".clip.yaml", ".clip.json").replace("  start: {clip: library/Hero.clip.json, at: [1, 2]}", "  start: {clip: library/Hero.clip.json, at: [1.25, 2]}\n  big: {clip: library/Block.clip.json, at: [2.2, 1], covers: [3, 1], high: 1}");
    for view in ["kind: iso, size: [64, 32], up: 16", SQUARE] {
        for shape in [ground(), odd(), Shape { opacity: 0.5, tint: Some("#0000ff".into()), tinted: 0.5, ..ground() }] {
            let map = map.replace("kind: iso, size: [64, 32], up: 16", view);
            let mut g = on_map(&map, std::slice::from_ref(&shape), "", "");
            well(&mut g, 1);
            let game = painted(&mut g);
            let mut library = strobe_player::Library::default();
            library.maps.insert("levels/hill.map.yaml".into(), std::sync::Arc::new(strobe_core::maps::read_map(&map).unwrap()));
            library.tiles.insert("levels/meadow.tiles.csv".into(), std::sync::Arc::new(strobe_player::strobe_map::TileSet::parse(TILES).unwrap()));
            for (n, c) in [("Hero", hero()), ("Coin", coin()), ("Block", plain(1))] { library.clips.insert(path(n), std::sync::Arc::new(c)); }
            let mut film = Painter::new();
            film.begin([0.0; 2], 1.0);
            film.scene(&stage(&[shape]), 1, &library);
            film.finish();
            assert_eq!((game.mesh.vertices.len(), &game.steps), (film.mesh.vertices.len(), &film.steps));
            assert!(game.mesh.vertices.len() >= 12);
            for (a, b) in game.mesh.vertices.iter().zip(&film.mesh.vertices) { assert!(a.color == b.color && (0..2).all(|i| (a.pos[i] - b.pos[i]).abs() < 0.01), "{a:?} {b:?}"); }
        }
    }
}

#[test]
fn a_map_moves_with_the_timeline_and_with_code() {
    // From frame 1 to 11 the box looks elsewhere and from nearer. What stands on it goes along.
    let far = Shape { look: Some([6.0, 1.0]), zoom: 2.0, ..ground() };
    let mut scene = stage(&[Shape { look: Some([1.0, 2.0]), ..ground() }]);
    scene.length = 11;
    scene.layers[0].keys[0].tween = Some(strobe_player::Ease::Linear);
    scene.layers[0].keys.push(strobe_player::Key { at: 11, tween: None, shapes: vec![far] });
    let map = HILL.replace(".clip.yaml", ".clip.json");
    let mut g = game(&[("scenes/main", scene), ("Hero", hero()), ("Coin", coin())], &[("levels/hill.map.yaml", &map), ("levels/meadow.tiles.csv", TILES)]);
    well(&mut g, 1);
    let (id, m) = (walker(&mut g), child(&mut g, "ground"));
    let foot = |g: &mut Game| g.world().to_scene(id, [16.0, 48.0]);
    let mut last = [0.0; 2];
    for n in 1..=9 {
        well(&mut g, 1);
        let p = foot(&mut g);
        let seen = painted(&mut g).mesh.vertices.iter().map(|v| v.pos).fold([f32::MAX, f32::MIN], |a, p| [a[0].min(p[0]), a[1].max(p[1])]);
        assert!(n == 1 || p != last, "{n} {p:?} {seen:?}");
        last = p;
    }
    // The size, the place and what is seen of the box are the code's.
    let mut g = on_map(&map, &[ground()], "", "");
    well(&mut g, 1);
    assert_eq!(m, child(&mut g, "ground"));
    let was = foot(&mut g);
    for (p, v) in [(Prop::X, 520.0), (Prop::Y, 260.0)] { g.world().set(m, p, v).unwrap(); }
    assert_eq!(foot(&mut g), [was[0] + 20.0, was[1] + 10.0]);
    // The middle of the box stays what it looks at.
    g.world().set(m, Prop::W, 600.0).unwrap();
    assert_eq!(foot(&mut g), [was[0] + 20.0, was[1] + 10.0]);
    assert!(!painted(&mut g).mesh.vertices.is_empty());
    g.world().set(m, Prop::Visible, 0.0).unwrap();
    assert!(painted(&mut g).mesh.vertices.is_empty());
}

#[test]
fn mistakes_are_explained() {
    let said = says(ground(), HILL, r#"
  const h = m.object("start");
  const other = this.add("Hero", { x: 1 });
  for (const f of [
    () => m.tile(NaN, 1), () => m.is("walk", 1), () => m.toScene(1, NaN), () => m.toTile(NaN, 1), () => m.is("wlak", 1, 1), () => m.tile(1, 1, "grund"), () => m.find("gras"),
    () => m.add("Coin", { x: 1, y: 2 }), () => m.add("Coin", { col: 1 }), () => m.add("Coin", { col: 1, row: 1, worth: 3 }), () => m.add("Coni", { col: 1, row: 1 }),
    () => m.stand(m, 1, 1), () => m.stand(this, 1, 1), () => m.stand("hero", 1, 1), () => m.leave(other), () => other.walk(m, [[1, 1]]),
    () => h.walk([[1, 1]]), () => h.walk(m, null), () => h.walk(m, [[1, 1.5]]), () => h.walk(m, [[1, 1]], { sped: 3 }), () => h.walk(m, [[1, 1]], { speed: 0 }), () => m.places(3),
  ]) try { f(); console.log("no error"); } catch (e) { console.log(e.message); }"#);
    let want = ["tile takes a column and a row, such as 3, 2, not NaN.", "is takes a column and a row, such as 3, 2, not undefined.", "toScene takes a column and a row, such as 3, 2, not NaN.", "toTile takes two numbers, not NaN.",
        "levels/meadow.tiles.csv has no column wlak. Did you mean walk?", "This map has no layer grund. It has ground and things.", "There is no tile gras in levels/meadow.tiles.csv. Did you mean grass?",
        "On a map a clip has a column and a row and no x: add(\"Coin\", { col, row }).", "add takes a column and a row, such as 3, 2, not undefined.", "add does not take worth. A setting of the clip goes into set: { worth: … }.", "There is no clip Coni in library/. Did you mean Coin?",
        "Only a clip can stand on a map.", "Only a clip can stand on a map.", "stand takes a clip first, such as this.hero, not \"hero\".", "Hero does not stand on this map. Put it there first: stand(clip, col, row).", "Hero does not stand on this map. Put it there first: stand(clip, col, row).",
        "walk takes a map first, such as this.scene.ground, not an object.", "walk takes a list of cells, such as [[1, 2], [2, 2]], not null.", "walk takes a list of cells, such as [[1, 2], [2, 2]], not this one.", "walk does not take sped. It takes speed.", "speed takes a number above 0, such as 3 for three tiles in a second, not 0.", "places takes a kind of place, not 3."];
    assert_eq!(said, want);
    // A field with a name that each clip on a map has, and a map whose tile set is missing.
    let mut g = game_with(HILL, "", "  col = 7;");
    assert_eq!(troubles(&steps(&mut g, 2)), ["library/Hero.ts:0:0 library/Hero.ts sets col as a field. Set this.col in start() instead."]);
    let mut g = game_with(&HILL.replace("meadow", "nowhere"), "", "");
    assert_eq!(troubles(&steps(&mut g, 3)), [":0:0 levels/hill.map.yaml cannot be shown. strobe check says why."]);
}
