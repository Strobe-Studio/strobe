//! Chance that can be repeated, and tables of a project, in a game's code.
mod common;
use common::*;
use std::time::{Duration, Instant};
use strobe_game::quick::{Game, Out};

const GUNS: &str = "name,price,ammo,auto,code,note\nrifle,12.5,30,true,007,\npistol,4,,FALSE,12,\"small, but\nquick\"\n\n\"big \"\"B\"\"\",100,1e3,true,A1,x\n";

/// A game of one empty scene whose start() runs this, with these files beside it.
fn run(code: &str, files: &[(&str, &str)]) -> Game {
    let main = format!("import {{ Scene, random, table, data }} from \"strobe\";\nexport default class Main extends Scene {{\n  start() {{\n{code}\n  }}\n}}\n");
    let mut all = vec![("scenes/main.ts", main.as_str())];
    all.extend(files);
    game(&[("scenes/main", plain(1))], &all)
}
/// What it writes. Nothing may be wrong.
fn says(code: &str, files: &[(&str, &str)]) -> Vec<String> { lines(&well(&mut run(code, files), 1)).into_iter().map(str::to_owned).collect() }
/// What is wrong with each of these, and where: the first one stands in line 4.
fn fails(code: &[&str], files: &[(&str, &str)]) -> Vec<String> {
    code.iter().map(|c| { let t = troubles(&run(c, files).step(Default::default())); assert_eq!(t.len(), 1, "{c}: {t:?}"); t[0].strip_prefix("scenes/main.ts:4:").unwrap_or_else(|| panic!("{t:?}")).split_once(' ').unwrap().1.to_owned() }).collect()
}

#[test]
fn the_first_ten_numbers() {
    // Worked out by another program from the published sfc32 and splitmix32.
    let ten = "647275419 720736219 2935747679 3959590554 1760388915 3582062282 2612835515 2422708869 974252439 1371029411";
    assert_eq!(says("console.log(random.seed); console.log(Array.from({ length: 10 }, () => random() * 2 ** 32).join(\" \"));", &[]), ["1", ten]);
    // Math.random is the same row of numbers, and setting the seed begins it again.
    assert_eq!(says("const a = [random(), Math.random(), random()]; random.seed = 1; const b = [Math.random(), random(), Math.random()]; console.log(a.join() === b.join(), Math.floor(1.5), Math.PI > 3);", &[]), ["true 1 true"]);
}

#[test]
fn chance_is_even() {
    let code = "const n = [0, 0, 0, 0, 0, 0]; for (let i = 0; i < 100000; i++) n[random.whole(-2, 3) + 2]++;
      console.log(n.join(\" \"));
      let yes = 0; for (let i = 0; i < 100000; i++) if (random.chance(0.3)) yes++;
      console.log(yes);
      const picked = new Set(); for (let i = 0; i < 100; i++) picked.add(random.pick([\"a\", \"b\", \"c\"]));
      console.log(picked.size, random.pick([]) === undefined, random.whole(4, 4), random.chance(0), random.chance(1));";
    let out = says(code, &[]);
    let counts: Vec<f64> = out[0].split(' ').map(|n| n.parse().unwrap()).collect();
    assert_eq!((counts.len(), counts.iter().sum::<f64>()), (6, 100_000.0));
    for n in counts { assert!((n * 6.0 / 100_000.0 - 1.0).abs() < 0.02, "{}", out[0]); }
    assert!((out[1].parse::<f64>().unwrap() / 30_000.0 - 1.0).abs() < 0.02, "{}", out[1]);
    assert_eq!(out[2], "3 true 4 false true");
}

#[test]
fn mix_keeps_everything() {
    let code = "const list = Array.from({ length: 50 }, (_, i) => i), mixed = random.mix(list);
      console.log(mixed !== list, list.every((n, i) => n === i), mixed.join() !== list.join(), mixed.sort((a, b) => a - b).join() === list.join());
      const first = [0, 0, 0]; for (let i = 0; i < 9000; i++) first[random.mix([0, 1, 2])[0]]++;
      console.log(first.every((n) => Math.abs(n - 3000) < 200), random.mix([]).length);";
    assert_eq!(says(code, &[]), ["true true true true", "true 0"]);
}

#[test]
fn a_seed_is_a_game() {
    let play = |seed: &str| says(&format!("{seed}\nconsole.log(random.seed, random.mix([1, 2, 3, 4, 5, 6, 7, 8]).join(\"\"), Math.random(), random.whole(1, 1000));"), &[]);
    assert_eq!(play(""), play(""));
    assert_eq!(play("random.seed = 7;"), play("random.seed = 7;"));
    assert!(play("random.seed = 7;")[0] != play("random.seed = 8;")[0] && play("random.seed = 1;") == play(""));
}

#[test]
fn wrong_chance_is_told() {
    let all = fails(&["random.whole(1.5, 6);", "random.whole(6, 1);", "random.pick(\"abc\");", "random.mix();", "random.chance(\"a\");", "random.seed = -1;", "random.seed = 1.5;"], &[]);
    assert_eq!(all, [
        "random.whole takes two whole numbers, such as 1 and 6, not 1.5.", "random.whole takes the smaller number first: random.whole(1, 6).",
        "random.pick takes a list, not \"abc\".", "random.mix takes a list, not undefined.", "random.chance takes a number from 0 to 1, not \"a\".",
        "seed takes a whole number from 0 to 4294967295, not -1.", "seed takes a whole number from 0 to 4294967295, not 1.5."]);
}

#[test]
fn a_table_is_read() {
    let code = "const guns = table(\"guns\");
      for (const r of guns) console.log(r);
      console.log(guns.length, guns.rows.length, guns.get(\"rifle\").price * 2, guns.get(\"knife\") === undefined, guns.get('big \"B\"').code);
      console.log(guns.find((r) => r.price < 10).name, guns.filter((r) => r.auto).length, guns.find((r) => r.price > 1000) === undefined);
      console.log(table(\"guns\") === guns, guns.rows[0] === guns.get(\"rifle\"), random.mix(guns.rows).length, Object.keys(guns.rows[0]).join());";
    assert_eq!(says(code, &[("data/guns.csv", GUNS)]), [
        r#"{"name":"rifle","price":12.5,"ammo":30,"auto":true,"code":"007","note":null}"#,
        r#"{"name":"pistol","price":4,"ammo":null,"auto":false,"code":"12","note":"small, but\nquick"}"#,
        r#"{"name":"big \"B\"","price":100,"ammo":1000,"auto":true,"code":"A1","note":"x"}"#,
        "3 3 25 true A1", "pistol 2 true", "true true 3 name,price,ammo,auto,code,note"]);
}

#[test]
fn names_and_types_of_columns() {
    // A name used twice, none at all, one that every object has, and numbers beside true.
    let files = [("data/odd.csv", "id;a;a;;__proto__;mixed\n1;2;3;4;5;true\n2;;;;;6\n1;9;;;;"), ("levels/waves.csv", "\u{feff}wave,at\r\n1,10\r\n2,20"), ("data/empty.csv", "")];
    let code = "const odd = table(\"odd\");
      console.log(odd.rows); console.log(Object.keys(odd.rows[0]).join(), odd.get(1).a, odd.get(\"2\").a);
      console.log(table(\"levels/waves\").get(2).at, table(\"data/empty\").length, table(\"empty\").get(\"x\") === undefined);";
    assert_eq!(says(code, &files), [
        r#"[{"id":1,"a":2,"__proto__":5,"mixed":"true"},{"id":2,"a":null,"__proto__":null,"mixed":"6"},{"id":1,"a":9,"__proto__":null,"mixed":null}]"#,
        "id,a,__proto__,mixed 2 null", "20 0 true"]);
}

#[test]
fn a_table_does_not_change() {
    let files = [("data/guns.csv", GUNS), ("data/story.json", "\u{feff}{ \"title\": \"Ada\", \"b\": 1, \"a\": [{ \"x\": 1 }] }")];
    let row = "A table does not change while playing. Copy the row: { ...row }.";
    let list = "A table does not change while playing. Copy the list: [...table.rows].";
    let wrong = fails(&["table(\"guns\").rows[0].price = 1;", "table(\"guns\").get(\"rifle\").speed = 1;", "delete table(\"guns\").rows[0].price;", "table(\"guns\").rows.sort((a, b) => a.price - b.price);", "table(\"guns\").rows.push({});", "table(\"guns\").find(\"rifle\");"], &files);
    assert_eq!(wrong, [row, row, row, list, list, "find takes a function such as (row) => row.price < 10, not \"rifle\"."]);
    for change in ["data(\"story\").title = \"\";", "data(\"story\").a[0].x = 2;", "data(\"story\").a.push(1);"] { fails(&[change], &files); }
    let code = "const mine = { ...table(\"guns\").get(\"rifle\") }; mine.price += 1; console.log(mine.price, mine.code, table(\"guns\").get(\"rifle\").price);
      const s = data(\"story\"); console.log(s.title, s.a[0].x, Object.keys(s).join(), data(\"story\") === s);";
    assert_eq!(says(code, &files), ["13.5 007 12.5", "Ada 1 title,b,a true"]);
}

#[test]
fn a_file_that_is_not_there() {
    let files = [("data/items.csv", "a\n1"), ("levels/waves.csv", "a\n1"), ("data/story.json", "{}"), ("data/broken.json", "{\n  \"a\": ,\n}")];
    let all = fails(&["table(\"itms\");", "table(\"items.csv\");", "table(\"story\");", "table(\"levels/wavs\");", "table(\"../items\");", "data(\"stry\");", "data(\"items\");", "data(\"broken\");", "table(3);", "data(\"\");"], &files);
    assert_eq!(all, [
        "There is no table itms in data/. Did you mean items?", "There is no table items.csv in data/. Did you mean items?", "There is no table story in data/.",
        "There is no table levels/wavs. Did you mean levels/waves?", "There is no table ../items.", "There is no stry.json in data/. Did you mean story?", "There is no items.json in data/.",
        "data/broken.json is not right JSON: expected value at line 2 column 8.",
        "table takes the name of a file in data/ without its ending, such as \"guns\", not 3.", "data takes the name of a file in data/ without its ending, such as \"story\", not \"\"."]);
}

#[test]
fn a_formula_is_not_a_number() {
    let files = [("data/guns.csv", "name,price,damage\nrifle,2,3\npistol,3,=B3*2\n=A2,\"=SUM(B2,B3)\",5\n")];
    let mut g = run("const g = table(\"guns\"); console.log(g.rows[1].damage, g.rows[0].damage + 1, g.rows[2].price, g.length); table(\"guns\");", &files);
    let out = well(&mut g, 1);
    assert_eq!(lines(&out), ["data/guns.csv C3 has a formula. Those are not worked out yet.", "null 4 null 3"]);
    let Out::Line { kind, at } = &out[0] else { panic!("{out:?}") };
    assert_eq!((*kind, at.path.as_str(), at.line), (strobe_game::quick::Kind::Warn, "scenes/main.ts", 4));
    assert_eq!(says("console.log(Number.isNaN(table(\"guns\").get(\"pistol\").damage));", &files)[1], "true");
}

#[test]
fn tables_are_there_before_the_game_starts() {
    let rules = "import { table, random } from \"strobe\";\nexport const guns = table(\"guns\");\nexport const first = random();\n";
    let main = "import { Scene } from \"strobe\";\nimport { guns, first } from \"../logic/rules\";\nexport default class Main extends Scene {\n  start() { console.log(guns.length, first); }\n}\n";
    let mut g = game(&[("scenes/main", plain(1))], &[("logic/rules.ts", rules), ("scenes/main.ts", main), ("data/guns.csv", GUNS)]);
    assert_eq!(lines(&well(&mut g, 1)), ["3 0.15070555242709816"]);
    let e = open(&[("scenes/main", plain(1))], &[("logic/rules.ts", rules), ("scenes/main.ts", main)]).err().unwrap();
    assert_eq!((e.path.as_str(), e.line, e.says.as_str()), ("logic/rules.ts", 2, "There is no table guns in data/."));
}

#[test]
fn many_rows_are_quick() {
    let rows: String = (0..10_000).map(|i| format!("gun {i},{},{}.5,true,\"a, b\"\n", i * 3, i)).collect();
    let text = format!("name,price,speed,auto,note\n{rows}");
    let mut g = run("this.guns = table(\"guns\"); }\n  update() { this.n = (this.n ?? 0) + 1; let sum = 0; for (let i = 0; i < 1000; i++) sum += this.guns.get(\"gun \" + i).price; if (this.n === 60) console.log(sum);", &[("data/guns.csv", &text)]);
    let mut best = Duration::MAX;
    let mut read = |g: &mut Game| { let t = Instant::now(); let out = well(g, 1); best = best.min(t.elapsed()); assert_eq!(lines(&out), [""; 0]); };
    assert_eq!(lines(&well(&mut g, 1)), [""; 0]);
    for _ in 0..5 { read(&mut run("table(\"guns\");", &[("data/guns.csv", &text)])); }
    // Every row as an object, once.
    let mut all = run("table(\"guns\"); }\n  update() { let n = 0; for (const r of table(\"guns\")) n += r.price; if (n !== 149985000) console.log(n);", &[("data/guns.csv", &text)]);
    let t = Instant::now();
    assert_eq!(lines(&well(&mut all, 1)), [""; 0]);
    let whole = t.elapsed();
    let t = Instant::now();
    assert_eq!(lines(&well(&mut g, 59)), ["1498500"]);
    println!("10,000 rows in {best:?}, all of them as objects too in {whole:?}, 1,000 rows asked for in a step in {:?}", t.elapsed() / 59);
    if !cfg!(debug_assertions) { assert!(best < Duration::from_millis(50), "{best:?}"); }
}
