//! Rule tests: what they can import, where they say that something failed, and that none leans on another.
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use strobe_code::tests::{Failure, LOADING, Part, Tested, What, run};
use strobe_code::{program, with_tests};
use strobe_core::{Project, script::NO_CARD};
use strobe_game::World;

const HEAD: &str = "import { test, it, describe, before, after, beforeEach, afterEach } from \"node:test\"; import assert from \"node:assert/strict\"; import { near, many } from \"strobe/test\";\n";

/// A project in a folder that goes away again.
struct Temp(PathBuf);
impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Temp {
    fn new(files: &[(&str, &str)]) -> Temp {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let t = Temp(std::env::temp_dir().join(format!("strobe-testing-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))));
        for (path, text) in [("strobe.yaml", "strobe: 1\nname: Test\n")].iter().chain(files) { let p = t.0.join(path); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, text).unwrap(); }
        t
    }
    /// With one file of tests, whose first line imports everything.
    fn one(body: &str) -> Temp { Temp::new(&[("tests/a.test.ts", &format!("{HEAD}{body}"))]) }
    fn project(&self) -> Project { Project::open(self.0.to_str().unwrap()).unwrap() }
    fn run(&self, words: &[&str]) -> Tested { self.with(What { words: words.iter().map(|w| w.to_string()).collect(), only: Some(Part::Rules), ..Default::default() }) }
    fn with(&self, what: What) -> Tested { run(&self.project(), &what, &mut |_| {}) }
    fn failed(&self) -> Vec<Failure> { self.run(&[]).rules.unwrap().failed }
    /// Each failure as "place name: what it says (from place)".
    fn says(&self) -> Vec<String> { self.failed().iter().map(line).collect() }
}
fn line(f: &Failure) -> String { format!("{}:{} {}: {}{}", f.path, f.line, f.name, f.says, f.from.as_ref().map_or(String::new(), |p| format!(" (from {p})"))) }

/// Runs each line as a test of its own. Gives what those say that failed, "" for the others.
fn each(lines: &[&str]) -> Vec<String> {
    let body: String = lines.iter().enumerate().map(|(i, l)| format!("test(\"{i}\", async () => {{ {l} }});\n")).collect();
    let t = Temp::one(&body);
    let mut out = vec![String::new(); lines.len()];
    for f in t.failed() { assert!(f.name != LOADING, "{f:?}"); assert_eq!(f.line as usize, f.name.parse::<usize>().unwrap() + 2, "{f:?}"); out[f.name.parse::<usize>().unwrap()] = f.says; }
    out
}

#[test]
fn every_assertion_right_and_wrong() {
    let right = [
        "assert(1); assert.ok({}); assert.equal(NaN, NaN); assert.strictEqual(\"a\", \"a\"); assert.notEqual(0, -0);",
        "assert.deepEqual({ a: [1] }, { a: [1] }); assert.deepStrictEqual([], []); assert.notDeepEqual([1], [\"1\"]);",
        "assert.match(\"abc\", /b/); assert.doesNotMatch(\"abc\", /x/); assert.doesNotThrow(() => 1);",
        "assert.throws(() => { throw new RangeError(\"far\"); }); assert.throws(() => { throw new RangeError(\"far\"); }, RangeError); assert.throws(() => { throw new RangeError(\"far\"); }, Error);",
        "assert.throws(() => { throw new RangeError(\"far\"); }, /^RangeError: far$/); assert.throws(() => { throw new Error(\"far\"); }, (e) => e.message === \"far\");",
        "assert.throws(() => { throw new Error(\"far\"); }, { message: \"far\" }); assert.throws(() => { throw new Error(\"far\"); }, { name: \"Error\", message: /^f/ }); assert.throws(() => { throw 1; }, \"a message\");",
        "await assert.rejects(Promise.reject(new Error(\"no\"))); await assert.rejects(async () => { throw new Error(\"no\"); }, /no/);",
        "assert.throws(() => assert.equal(1, 2), { name: \"AssertionError\", code: \"ERR_ASSERTION\", actual: 1, expected: 2 }); near(0.1 + 0.2, 0.3); near(5, 6, 1);",
        "assert.throws(() => assert.fail(\"so\"), /so/); assert.throws(() => assert.ok(false, new TypeError(\"mine\")), TypeError);",
    ];
    assert_eq!(each(&right), vec![""; right.len()]);
    let wrong = [
        ("assert(0)", "expected something true, came 0"),
        ("assert.ok(null, \"there is one\")", "there is one: expected something true, came null"),
        ("assert.equal(58, 68)", "expected 68, came 58"),
        ("assert.equal(0, -0)", "expected -0, came 0"),
        ("assert.strictEqual(\"1\", 1, \"sum\")", "sum: expected 1, came \"1\""),
        ("assert.equal({}, {})", "expected {}, came {}, which is another one"),
        ("assert.equal(1)", "equal needs two values: what came and what was expected."),
        ("assert.notEqual(5, 5)", "expected anything but 5, came 5"),
        ("assert.deepEqual([{ health: 1 }, { health: 55 }], [{ health: 1 }, { health: 70 }])", "at [1].health: expected 70, came 55"),
        ("assert.deepEqual([1, 2], [1, 2, 3])", "at [2]: expected 3, came nothing"),
        ("assert.deepStrictEqual(new Map([[\"a b\", { x: 1 }]]), new Map([[\"a b\", { x: 2 }]]))", "at .get(\"a b\").x: expected 2, came 1"),
        ("class A { x = 1 } assert.deepEqual(new A(), { x: 1 })", "expected { x: 1 }, came A { x: 1 }"),
        ("assert.notDeepEqual([1], [1])", "expected anything but [1], came [1]"),
        ("assert.match(\"abc\", /x/)", "expected something like /x/, came \"abc\""),
        ("assert.doesNotMatch(\"abc\", /b/)", "expected nothing like /b/, came \"abc\""),
        ("assert.throws(() => 1)", "expected an error, came none"),
        ("assert.throws(() => { throw new Error(\"far\"); }, RangeError)", "expected an error of RangeError, came Error: far"),
        ("assert.throws(() => { throw new Error(\"far\"); }, /near/)", "expected an error like /near/, came Error: far"),
        ("assert.throws(() => { throw new Error(\"far\"); }, () => false)", "expected true from the function that looks at the error, came false for Error: far"),
        ("assert.throws(() => { throw new Error(\"far\"); }, { message: \"near\" })", "at .message: expected \"near\", came \"far\""),
        ("assert.doesNotThrow(() => { throw new Error(\"far\"); })", "expected no error, came Error: far"),
        ("await assert.rejects(Promise.resolve(1), /x/, \"late\")", "late: expected an error: /x/, came none"),
        ("await null; await assert.rejects(Promise.reject(new Error(\"a\")), /b/)", "expected an error like /b/, came Error: a"),
        ("assert.fail()", "failed"),
        ("assert.fail(\"never here\")", "never here"),
        ("near(1, 2, 0.5)", "expected 2 or at most 0.5 beside it, came 1"),
        ("near(NaN, 2)", "expected 2 or at most 0.001 beside it, came NaN"),
        ("assert.partialDeepStrictEqual({}, {})", "node:assert's partialDeepStrictEqual is not here. These are: ok, equal, notEqual, deepEqual, notDeepEqual, strictEqual, deepStrictEqual, match, doesNotMatch, throws, doesNotThrow, rejects, fail."),
        ("test.mock.fn()", "node:test's mock is not here. These are: test, it, describe, before, after, beforeEach, afterEach."),
        ("throw \"a word\"", "threw \"a word\""),
        ("Promise.reject(new Error(\"nobody waits\"))", "nobody waits"),
        ("await new Promise(() => {})", "The test waits for something that never comes."),
        ("test(\"inner\", () => {})", "test cannot be called inside a test. Use describe to put tests together."),
    ];
    let got = each(&wrong.map(|w| w.0));
    for ((code, want), got) in wrong.iter().zip(got) { assert_eq!(got, *want, "{code}"); }
    // Long values are cut, and long texts show where they part.
    let long = each(&["assert.equal(\"a\".repeat(500) + \"b\", \"a\".repeat(500) + \"c\")", "assert.equal(Array(5000).fill(1), 1)", "const a = Array(3000).fill(\"é\"); a[2999] = 1; assert.deepEqual(a, Array(3000).fill(\"é\"))"]);
    assert_eq!(long[0], format!("expected \"…{0}c\", came \"…{0}b\"", "a".repeat(20)));
    assert!(long[1].chars().count() < 200 && long[1].contains('…'), "{}", long[1]);
    assert_eq!(long[2], "at [2999]: expected \"é\", came 1");
}

/// What Node 26 says of these with assert.deepEqual of node:assert/strict. Worked out once with it.
const PAIRS: &[(bool, &str, &str)] = &[
    (true, r#"1"#, r#"1"#),
    (false, r#"1"#, r#""1""#),
    (true, r#"NaN"#, r#"NaN"#),
    (false, r#"0"#, r#"-0"#),
    (false, r#"null"#, r#"undefined"#),
    (true, r#""a""#, r#""a""#),
    (true, r#"10n"#, r#"10n"#),
    (false, r#"10n"#, r#"10"#),
    (true, r#"[1, 2, 3]"#, r#"[1, 2, 3]"#),
    (false, r#"[1, 2]"#, r#"[1, 2, 3]"#),
    (false, r#"[1, 2, 3]"#, r#"[1, 3, 2]"#),
    (false, r#"[, 1]"#, r#"[undefined, 1]"#),
    (false, r#"[1, , ]"#, r#"[1]"#),
    (false, r#"[]"#, r#"{}"#),
    (true, r#"{ a: 1, b: 2 }"#, r#"{ b: 2, a: 1 }"#),
    (false, r#"{ a: undefined }"#, r#"{}"#),
    (false, r#"{ a: undefined }"#, r#"{ b: undefined }"#),
    (true, r#"{ a: { b: [1, { c: 2 }] } }"#, r#"{ a: { b: [1, { c: 2 }] } }"#),
    (false, r#"{ a: { b: [1, { c: 2 }] } }"#, r#"{ a: { b: [1, { c: 3 }] } }"#),
    (false, r#"new (class A { x = 1 })()"#, r#"{ x: 1 }"#),
    (false, r#"Object.create(null)"#, r#"{}"#),
    (false, r#"Object.assign([1], { x: 1 })"#, r#"[1]"#),
    (true, r#"new Map([["a", { n: 1 }], ["b", 2]])"#, r#"new Map([["b", 2], ["a", { n: 1 }]])"#),
    (false, r#"new Map([["a", 1]])"#, r#"new Map([["a", 2]])"#),
    (false, r#"new Map([["a", undefined]])"#, r#"new Map([["b", undefined]])"#),
    (true, r#"new Map([[{ k: 1 }, 1]])"#, r#"new Map([[{ k: 1 }, 1]])"#),
    (false, r#"new Map([[{ k: 1 }, 1]])"#, r#"new Map([[{ k: 1 }, 2]])"#),
    (true, r#"new Set([1, 2])"#, r#"new Set([2, 1])"#),
    (true, r#"new Set([{ a: 1 }, { a: 2 }])"#, r#"new Set([{ a: 2 }, { a: 1 }])"#),
    (false, r#"new Set([{ a: 1 }, { a: 1 }])"#, r#"new Set([{ a: 1 }, { a: 2 }])"#),
    (false, r#"new Set([1])"#, r#"new Set(["1"])"#),
    (true, r#"new Date(5)"#, r#"new Date(5)"#),
    (false, r#"new Date(5)"#, r#"new Date(6)"#),
    (true, r#"/a/g"#, r#"/a/g"#),
    (false, r#"/a/g"#, r#"/a/i"#),
    (true, r#"new Error("a")"#, r#"new Error("a")"#),
    (false, r#"new Error("a")"#, r#"new Error("b")"#),
    (false, r#"new Error("a")"#, r#"new TypeError("a")"#),
    (true, r#"Object(1)"#, r#"Object(1)"#),
    (false, r#"Object(1)"#, r#"1"#),
    (true, r#"new Uint8Array([1, 2])"#, r#"new Uint8Array([1, 2])"#),
    (false, r#"new Float32Array([0])"#, r#"new Float32Array([-0])"#),
    (false, r#"{ [Symbol.for("s")]: 1 }"#, r#"{ [Symbol.for("s")]: 2 }"#),
    (true, r#"Object.defineProperty({}, "h", { value: 1 })"#, r#"{}"#),
    (false, r#"() => 1"#, r#"() => 1"#),
    (true, r#"ring(1)"#, r#"ring(1)"#),
    (false, r#"ring(1)"#, r#"ring(2)"#),
    (true, r#"{ a: [], b: [] }"#, r#"same()"#),
    (false, r#"Object.assign(new Date(5), { x: 1 })"#, r#"new Date(5)"#),
    (false, r#"new Map([[1, 1]])"#, r#"new Set([1])"#),
    (false, r#"new Error("a", { cause: 1 })"#, r#"new Error("a", { cause: 2 })"#),
    (false, r#"new Uint8Array([1, 2]).buffer"#, r#"new Uint8Array([1, 3]).buffer"#),
];

#[test]
fn deep_equal_says_what_node_says() {
    let body: String = PAIRS.iter().enumerate().map(|(i, (same, a, b))| format!("test(\"{i}\", () => assert.{}(({a}), ({b})));\n", if *same { "deepEqual" } else { "notDeepEqual" })).collect();
    let t = Temp::one(&format!("const ring = (n) => {{ const o = {{ n }}; o.me = o; return o; }};\nconst same = () => {{ const l = []; return {{ a: l, b: l }}; }};\n{body}"));
    let failed: Vec<String> = t.failed().iter().map(|f| format!("{:?} {}", f.name.parse().map(|i: usize| PAIRS[i]), f.says)).collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert!(PAIRS.len() >= 40 && t.run(&[]).rules.unwrap().count == PAIRS.len());
}

#[test]
fn tests_and_what_belongs_around_them() {
    let t = Temp::one("const did: string[] = [];
const note = (s: string) => () => { did.push(s); };
before(note(\"before\")); beforeEach(note(\"each\")); afterEach(note(\"done\"));
describe(\"outer\", () => {
  before(note(\"outer before\")); beforeEach(async () => { await null; did.push(\"outer each\"); });
  afterEach(note(\"outer done\")); after(() => { did.push(\"outer after\"); });
  after(() => { console.log(did.join(\", \")); });
  it(\"inner\", () => { did.push(\"test\"); assert.fail(\"told first\"); });
});
after(() => { did.push(\"after\"); console.log(did.at(-1)); throw new Error(\"told never\"); });
test(\"many lines\", () => { for (let i = 0; i < 30; i++) console.log(i); assert.fail(); });
test(function named() { assert.fail(); });
test({ skip: true }, () => {});
test(\"without a function\");
it.skip(\"left out\", () => { assert.fail(); });
describe(\"off\", { skip: \"later\" }, () => { test(\"left out too\", () => { assert.fail(); }); });
");
    let r = t.run(&[]).rules.unwrap();
    assert_eq!((r.count, r.skipped, r.only), (7, 4, None));
    let names: Vec<&str> = r.failed.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["outer > inner", "many lines", "named"]);
    assert_eq!((&*r.failed[0].says, r.failed[0].line), ("told first", 9));
    // In the order in which Node calls them.
    assert_eq!(r.failed[0].printed, ["before, outer before, each, outer each, test, outer done, done, outer after", "after"]);
    assert_eq!((r.failed[1].printed.len(), r.failed[1].printed.last().unwrap().as_str()), (10, "and 22 more"));
    // What cannot be done is said.
    let says = |body: &str| Temp::one(body).says();
    assert_eq!(says("test(\"a\", { todo: true }, () => {});"), ["tests/a.test.ts:2 while loading: test takes skip, only and timeout, not todo."]);
    assert_eq!(says("describe(\"a\", async () => {});"), ["tests/a.test.ts:2 while loading: describe takes a function without async. What has to wait goes into before."]);
}

#[test]
fn only_and_words() {
    let t = Temp::new(&[
        ("tests/a.test.ts", &format!("{HEAD}test(\"one\", () => {{ assert.fail(); }});\ntest.only(\"two\", () => {{}});\ndescribe.only(\"Group\", () => {{ test(\"three\", () => {{}}); test(\"four\", () => {{}}); }});\ntest.only.length;")),
        ("logic/b.test.ts", &format!("{HEAD}test(\"five\", () => {{ assert.fail(); }});\ntest.skip(\"six\", () => {{}});")),
        ("logic/help.test.ts", "export const x = 1;"),
    ]);
    let r = |words: &[&str]| { let r = t.run(words).rules.unwrap(); (r.count, r.only, r.skipped, r.failed.len()) };
    assert_eq!(r(&[]), (6, Some(3), 0, 0));
    assert_eq!(r(&["logic/"]), (2, None, 1, 1));
    assert_eq!(r(&["GROUP"]), (2, Some(2), 0, 0));
    assert_eq!(r(&["one", "five"]), (2, None, 0, 2));
    assert_eq!(r(&["nothing"]), (0, None, 0, 0));
}

const RULES: &str = "import { random, table } from \"strobe\";
export const state = { n: 0 };
export function burst(s: any) {
  return s.guns.rifle;
}
export async function later() { await null; burst({}); }
export function forever() { for (;;) {} }
export const roll = () => [random(), Math.random(), random.whole(1, 1000)].join();
export const guns = () => table(\"guns\").get(\"rifle\").damage;
";

#[test]
fn a_failure_has_its_place() {
    let head = format!("{}import {{ burst, later }} from \"../rules.ts\"; import {{ must, mustLater }} from \"./help.test.ts\";\n", HEAD);
    let body = "test(\"directly\", () => {
  assert.equal(1, 2);
});
test(\"helper\", () => {
  must(1,
    2);
});
test(\"code\", () => {
  burst({});
});
test(\"await\", async () => {
  await null;
  assert.equal(1, 2);
});
test(\"code behind await\", async () => {
  await later();
});
test(\"helper behind await\", async () => {
  await mustLater(1, 2);
});
describe(\"each\", () => {
  beforeEach(() => {
    burst({});
  });
  test(\"in it\", () => {});
});
";
    let help = "import assert from \"node:assert\";\nexport const must = (a: any, b: any) => {\n  assert.equal(a, b);\n};\nexport async function mustLater(a: any, b: any) { await null; assert.equal(a, b); }\n";
    let t = Temp::new(&[("logic/rules.ts", RULES), ("logic/tests/help.test.ts", help), ("logic/tests/a.test.ts", &(head + body))]);
    assert_eq!(t.says(), [
        "logic/tests/a.test.ts:4 directly: expected 2, came 1",
        "logic/tests/a.test.ts:7 helper: expected 2, came 1",
        "logic/rules.ts:4 code: cannot read property 'rifle' of undefined (from logic/tests/a.test.ts:11)",
        "logic/tests/a.test.ts:15 await: expected 2, came 1",
        // Nobody knows any more which line waited, so these are the lines of the tests.
        "logic/rules.ts:4 code behind await: cannot read property 'rifle' of undefined (from logic/tests/a.test.ts:17)",
        "logic/tests/a.test.ts:20 helper behind await: expected 2, came 1 (from logic/tests/help.test.ts:5)",
        "logic/rules.ts:4 each > in it: cannot read property 'rifle' of undefined (from logic/tests/a.test.ts:25)",
    ]);
}

#[test]
fn a_file_that_cannot_be_loaded_is_told_and_the_others_run() {
    let t = Temp::new(&[
        ("logic/bad.ts", "\nlet x = (;"), ("logic/throws.ts", "\nnull.x;"), ("logic/rules.ts", RULES),
        ("tests/a.test.ts", "import { test } from \"node:test\";\ntest(\"good\", () => {});"),
        ("tests/b.test.ts", "import \"../logic/bad.ts\";"),
        ("tests/c.test.ts", "const y = ;"),
        ("tests/d.test.ts", "\nthrow new Error(\"top\");"),
        ("tests/e.test.ts", "import {\n  nothing,\n} from \"../logic/rules.ts\";"),
        ("tests/f.test.ts", "import \"../logic/throws.ts\";"),
        ("tests/g.test.ts", "import \"../logic/throws.ts\";"),
        ("tests/h.test.ts", "await new Promise(() => {});"),
        ("tests/i.test.ts", "import { mock } from \"node:test\";\nimport cp from \"node:child_process\";\nimport \"left-pad\";"),
    ]);
    assert_eq!(t.says(), [
        "logic/bad.ts:2 while loading: Expression expected   (1 test file was not run because of it)",
        "tests/c.test.ts:1 while loading: Expression expected",
        "tests/d.test.ts:2 while loading: top",
        "tests/e.test.ts:2 while loading: logic/rules exports no nothing.",
        "logic/throws.ts:2 while loading: cannot read property 'x' of null",
        "tests/h.test.ts:0 while loading: The file waits for something that never comes.",
        "tests/i.test.ts:1 while loading: node:test's mock is not here. These are: test, it, describe, before, after, beforeEach, afterEach.",
        "tests/i.test.ts:2 while loading: node:child_process is not here. A test can import node:test, node:assert/strict, node:assert, node:fs, strobe/test and strobe.",
        "tests/i.test.ts:3 while loading: Strobe has no packages. Put the code in logic/ and import it from there.",
    ]);
    assert_eq!(t.run(&[]).rules.unwrap().count, 1);
}

#[test]
fn a_test_reads_the_projects_files_and_nothing_else() {
    let t = Temp::new(&[
        ("data/guns.csv", "name,damage\nrifle,55\n"), ("data/ä b.txt", "ümlaut"),
        ("logic/tests/help.test.ts", "import { readFileSync } from \"node:fs\";\nconst root = new URL(\"../../\", import.meta.url);\nexport const read = (path: string) => readFileSync(new URL(path, root), \"utf8\");\nexport const url = import.meta.url;\n"),
        ("logic/tests/a.test.ts", &format!("{HEAD}import {{ readFileSync }} from \"node:fs\"; import {{ read, url }} from \"./help.test.ts\";
test(\"reads\", () => {{
  assert.equal(url, \"file:///logic/tests/help.test.ts\");
  assert.equal(read(\"data/guns.csv\"), \"name,damage\\nrifle,55\\n\");
  assert.equal(read(\"data/ä b.txt\"), \"ümlaut\");
  assert.equal(readFileSync(\"data/guns.csv\", {{ encoding: \"utf-8\" }}).length, 21);
  assert.equal(new URL(\"./a/../b c.txt?x#y\", url).href, \"file:///logic/tests/b%20c.txt?x#y\");
  assert.throws(() => read(\"data/none.csv\"), {{ code: \"ENOENT\" }});
  assert.throws(() => new URL(\"https://example.com\"), TypeError);
}});
test(\"out\", () => {{ readFileSync(\"../secret\", \"utf8\"); }});
test(\"out by an address\", () => {{ read(\"../secret\"); }});
test(\"out and in again\", () => {{ readFileSync(new URL(\"data/guns.csv\", new URL(\"../../../\", url)), \"utf8\"); }});
test(\"bytes\", () => {{ readFileSync(\"data/guns.csv\"); }});
")),
    ]);
    let says: Vec<String> = t.failed().into_iter().map(|f| f.says).collect();
    assert_eq!(says.len(), 4, "{says:#?}");
    assert!(says[..3].iter().all(|s| s.ends_with("is outside the project. A test reads only the project's files.")), "{says:#?}");
    assert!(says[3].contains("\"utf8\""), "{says:#?}");
}

#[cfg(unix)]
#[test]
fn a_link_out_of_the_project_is_not_followed() {
    let (out, t) = (Temp::new(&[("secret.txt", "hidden")]), Temp::one("import { readFileSync } from \"node:fs\"; test(\"a\", () => { readFileSync(\"link/secret.txt\", \"utf8\"); });"));
    std::os::unix::fs::symlink(&out.0, t.0.join("link")).unwrap();
    assert_eq!(t.says(), ["tests/a.test.ts:2 a: \"link/secret.txt\" is outside the project."]);
}

#[test]
fn no_test_leans_on_another() {
    let t = Temp::new(&[("logic/rules.ts", RULES), ("tests/a.test.ts", &format!("{HEAD}import {{ state, roll }} from \"../logic/rules.ts\";
for (const name of [\"first\", \"second\"]) test(name, () => {{ state.n++; console.log(state.n, roll(), Math.random()); assert.fail(); }});"))]);
    let f = t.failed();
    assert_eq!(f.len(), 2);
    assert!(f[0].printed[0].starts_with("1 0.") && f[0].printed == f[1].printed, "{f:#?}");
}

#[test]
fn without_a_scene() {
    let t = Temp::new(&[("logic/rules.ts", RULES), ("data/guns.csv", "name,damage\nrifle,55\n"), ("data/story.json", "{\"a\": [1]}"), ("library/Ball.clip.json", "{\"strobe\":1,\"name\":\"T\",\"size\":[9,9],\"fps\":60,\"length\":1,\"layers\":[]}"),
        ("library/Ball.ts", "import { Clip, keys } from \"strobe\";\nexport default class Ball extends Clip { static speed = 3; update() { keys.down(\"left\"); } }\n"),
        ("tests/a.test.ts", &format!("{HEAD}import Ball from \"../library/Ball.ts\"; import {{ guns }} from \"../logic/rules.ts\"; import {{ keys, game, pointer, data, table, Scene }} from \"strobe\";
test(\"works\", () => {{ assert.equal(guns(), 55); assert.deepEqual(table(\"guns\").rows, [{{ name: \"rifle\", damage: 55 }}]); assert.deepEqual(data(\"story\"), {{ a: [1] }}); assert.equal(Ball.speed, 3); }});
test(\"1\", () => {{ new Ball(); }});
test(\"2\", () => {{ keys.down(\"left\"); }});
test(\"3\", () => {{ game.time; }});
test(\"4\", () => {{ pointer.x; }});
test(\"5\", () => {{ Ball.prototype.update(); }});
test(\"6\", () => {{ new Scene(); }});
"))]);
    let f = t.failed();
    assert_eq!(f.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["1", "2", "3", "4", "5", "6"], "{f:#?}");
    assert!(f.iter().all(|f| f.says == "There is no game in a rule test. Use a play script."), "{f:#?}");
}

#[test]
fn a_loop_without_end_is_stopped_and_the_others_run() {
    let t = Temp::new(&[("logic/rules.ts", RULES), ("tests/a.test.ts", &format!("{HEAD}import {{ forever }} from \"../logic/rules.ts\";
test(\"loop\", {{ timeout: 200 }}, () => {{ try {{ forever(); }} catch {{}} }});
test(\"behind await\", {{ timeout: 200 }}, async () => {{ await null; forever(); }});
test(\"promises\", {{ timeout: 200 }}, async () => {{ for (;;) await null; }});
describe(\"all in it\", {{ timeout: 200 }}, () => {{ test(\"loop\", () => {{ for (;;) {{}} }}); }});
test(\"good\", () => {{}});
test(\"bad\", () => {{ assert.fail(); }});
"))]);
    const LATE: &str = "longer than 0.2 seconds. Is there a loop that never ends?";
    assert_eq!(t.says(), [
        format!("logic/rules.ts:7 loop: {LATE} (from tests/a.test.ts:3)"), format!("logic/rules.ts:7 behind await: {LATE} (from tests/a.test.ts:4)"),
        format!("tests/a.test.ts:5 promises: {LATE}"), format!("tests/a.test.ts:6 all in it > loop: {LATE}"), "tests/a.test.ts:8 bad: failed".into(),
    ]);
}

/// Logic with a value that outlives a game, and one that does not.
const GAMES: &str = "import { random } from \"strobe\";
let played = 0;
export const kept = () => ++played;
export const drawn = () => [random.seed, random(), Math.random()].join();
";

/// A project with one file of tests that play GAMES.
fn games(body: &str) -> Temp { Temp::new(&[("logic/games.ts", GAMES), ("tests/a.test.ts", &format!("{HEAD}import {{ kept, drawn }} from \"../logic/games.ts\";\n{body}"))]) }
fn rules(more: What) -> What { What { only: Some(Part::Rules), ..more } }

#[test]
fn many_games_with_every_seed() {
    let t = games("many(\"all pass\", 300, (seed) => { assert.ok(Number.isInteger(seed) && seed >= 1); assert.ok(drawn().startsWith(`${seed},`)); });
many(\"some fail\", 300, async (seed) => { await null; console.log(drawn()); assert.ok(seed !== 17 && seed !== 40, `turn ${seed}`); });
test(\"one more\", () => { assert.ok(drawn().startsWith(\"1,\")); });
many(\"left out\", 5, { skip: true }, () => { assert.fail(); });
");
    let r = t.run(&[]).rules.unwrap();
    assert_eq!((r.count, r.skipped, r.games.as_ref().unwrap().count, r.failed.len()), (4, 1, 600, 1));
    let f = &r.failed[0];
    assert_eq!((line(f).as_str(), f.seed), ("tests/a.test.ts:4 some fail: 2 of 300 failed. Seed 17: turn 17: expected something true, came false. Again: strobe test tests/a.test.ts --seed 17", Some(17)));
    // Only what this game printed. Its chance is that of its seed, whoever was before it.
    assert!(f.printed.len() == 1 && f.printed[0].starts_with("17,0."), "{f:#?}");
    // One seed, and nothing but games.
    let one = |seed: u32| t.with(rules(What { seed: Some(seed), ..Default::default() })).rules.unwrap();
    let r = one(17);
    assert_eq!((r.count, r.games.unwrap().count, r.failed.len()), (3, 2, 1));
    assert_eq!((r.failed[0].says.as_str(), &r.failed[0].printed), ("Seed 17: turn 17: expected something true, came false", &f.printed));
    assert_eq!(one(18).failed, []);
    let all = t.with(What { seed: Some(18), ..Default::default() });
    assert!(all.ok && all.check.is_none() && all.play.is_none());
    // As many as one likes.
    let some = |games: u32| { let r = t.with(rules(What { games: Some(games), ..Default::default() })).rules.unwrap(); (r.games.unwrap().count, r.failed.first().map(|f| f.says.split('.').next().unwrap().to_owned())) };
    assert_eq!(some(10), (20, None));
    assert_eq!(some(1000), (2000, Some("2 of 1000 failed".into())));
}

#[test]
fn many_stops_after_twenty_failures_and_always_says_the_same() {
    let t = games("many(\"every third\", 3000, (seed) => { assert.notEqual(seed % 3, 0); });
many(\"always\", 90, () => { assert.fail(\"no\"); });
many(\"leans\", 100, () => { assert.ok(kept() < 4); });
many(\"good\", 100, () => {});
");
    let with = |threads: usize| { let mut r = t.with(rules(What { threads: Some(threads), ..Default::default() })).rules.unwrap(); r.games.as_mut().unwrap().seconds = 0.0; r };
    let one = with(1);
    assert_eq!(one.failed.iter().map(|f| f.says.as_str()).collect::<Vec<_>>(), [
        "20 of the first 60 failed, and no more were played. Seed 3: expected anything but 0, came 0. Again: strobe test tests/a.test.ts --seed 3",
        "20 of the first 20 failed, and no more were played. Seed 1: no. Again: strobe test tests/a.test.ts --seed 1",
        "20 of the first 99 failed, and no more were played. Seed 4: expected something true, came false. Seed 4 fails only after other games. Something in logic/ keeps a value from one game to the next.",
    ]);
    assert_eq!(one.games.as_ref().unwrap().count, 60 + 20 + 99 + 100);
    for _ in 0..3 { assert_eq!(with(8), one); }
}

#[test]
fn many_has_a_time_for_all_of_its_games() {
    let t = games("many(\"loop\", 30, { timeout: 500 }, (seed) => { while (seed === 7) {} });
many(\"good\", 30, () => {});
");
    for threads in [1, 8] {
        assert_eq!(t.with(rules(What { threads: Some(threads), ..Default::default() })).rules.unwrap().failed.iter().map(line).collect::<Vec<_>>(),
            ["tests/a.test.ts:3 loop: Seed 7 was not over when the 0.5 seconds were. Is there a loop that never ends? Again: strobe test tests/a.test.ts --seed 7"], "{threads}");
    }
    // Each game is short, and there are too many of them.
    let t = games("many(\"slow\", 100000, { timeout: 600 }, () => { const end = Date.now() + 20; while (Date.now() < end) {} });");
    let f = &t.failed()[0];
    assert!(f.says.starts_with("Only ") && f.says.ends_with(" of 100000 games were over in 0.6 seconds. Give them more time, in milliseconds: many(name, 100000, { timeout: 2400 }, …)"), "{f:?}");
    // The time for the whole run is another one.
    let t = games("many(\"loop\", 30, () => { for (;;) {} });");
    let r = t.with(rules(What { most: Duration::from_millis(400), ..Default::default() }));
    assert_eq!((r.ok, r.not_run, r.rules.unwrap().failed), (false, vec!["tests/a.test.ts".to_owned()], vec![]));
}

#[test]
fn many_says_how_it_is_written() {
    let says = |body: &str| games(body).says().join("");
    assert_eq!(says("many(\"a\", () => {});"), "tests/a.test.ts:3 while loading: many takes how many games as its second value, a whole number from 1 to 1000000, not function without a name.");
    assert!(says("many(300, () => {});").contains("many takes a name first"));
    assert!(says("many(\"a\", 3, { seeds: 1 }, () => {});").contains("many takes skip, only and timeout, not seeds."));
    // What stands around a test stands around each game.
    assert_eq!(says("let n = 0; beforeEach(() => { n = 0; }); many(\"a\", 50, () => { n++; assert.equal(n, 1); });"), "");
}

#[test]
fn it_ends_when_the_time_is_over_or_somebody_stops_it() {
    let t = Temp::one("test(\"loop\", () => { for (;;) {} });\ntest(\"good\", () => {});");
    let what = What { only: Some(Part::Rules), most: Duration::from_millis(400), ..Default::default() };
    let r = t.with(what.clone());
    assert_eq!((r.ok, r.not_run, r.rules.unwrap().failed), (false, vec!["tests/a.test.ts".to_owned()], vec![]));
    let what = What { most: Duration::from_secs(100), ..what };
    let (halt, began) = (what.halt.clone(), Instant::now());
    std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(300)); halt.store(true, Ordering::Relaxed); });
    assert_eq!(t.with(what).not_run, ["tests/a.test.ts"]);
    assert!(began.elapsed() < Duration::from_secs(20));
}

#[test]
fn play_scripts_are_part_of_it() {
    let scene = "{\"strobe\":1,\"name\":\"T\",\"size\":[9,9],\"fps\":60,\"length\":1,\"layers\":[{\"id\":\"l\",\"name\":\"l\",\"keys\":[{\"at\":1,\"shapes\":[]}]}]}";
    let t = Temp::new(&[
        ("scenes/main.scene.json", scene), ("tests/a.test.ts", &format!("{HEAD}test(\"good\", () => {{}});")),
        ("tests/good.play.yaml", "scene: main\nsteps:\n  - wait: 2\n"),
        ("tests/bad.play.yaml", "scene: main\nsteps:\n  - wait: 2\n  - expect: step == 5\n"),
        ("tests/seen.play.yaml", "scene: main\nsteps:\n  - picture: a.png\n"),
    ]);
    fn none(_: &mut World, _: &Path) -> Result<(), String> { Err(format!("{NO_CARD}: none")) }
    let mut told = vec![];
    let r = run(&t.project(), &What { draw: none, ..Default::default() }, &mut |p| told.push(*p));
    let play = r.play.as_ref().unwrap();
    let says: Vec<_> = play.failed.iter().flat_map(|p| &p.wrong).map(|w| format!("{}:{} {:?} {}", w.path, w.line, w.step, w.says)).collect();
    assert_eq!((play.count, says), (3, vec!["tests/bad.play.yaml:4 Some(2) expect step == 5   it is 2".to_owned(), "tests/seen.play.yaml:3 Some(1) was not run to its end. No graphics card to draw with: none".into()]));
    assert_eq!((r.check.as_deref(), r.count(), r.to_mend(), r.ok), (Some(&[][..]), 4, 2, false));
    assert_eq!(told.iter().map(|p| (p.part, p.done, p.of)).collect::<Vec<_>>(), [(Part::Check, 1, 1), (Part::Rules, 1, 1), (Part::Play, 1, 3), (Part::Play, 2, 3), (Part::Play, 3, 3)]);
}

#[test]
fn the_game_never_loads_its_tests() {
    let t = Temp::new(&[("logic/rules.ts", RULES), ("logic/a.test.ts", HEAD), ("tests/b.test.ts", HEAD), ("library/c.test.ts", HEAD)]);
    let names = |p: strobe_code::Program| { assert_eq!(p.wrong, []); p.modules.into_iter().map(|m| m.name).collect::<Vec<_>>() };
    assert_eq!(names(program(&t.project())), ["logic/rules"]);
    assert_eq!(names(with_tests(&t.project())), ["logic/a.test", "logic/rules", "tests/b.test"]);
}

#[test]
fn ten_times_the_same() {
    let t = Temp::new(&[("logic/rules.ts", RULES), ("tests/a.test.ts", &format!("{HEAD}import {{ roll }} from \"../logic/rules.ts\";\nfor (let i = 0; i < 20; i++) test(`t${{i}}`, () => {{ console.log(roll()); assert.equal(i % 3, 0); }});")), ("tests/b.test.ts", &format!("{HEAD}test(\"b\", () => {{ assert.fail(); }});"))]);
    let once = || Tested { seconds: 0.0, ..t.with(What::default()) };
    let first = once();
    assert_eq!(first.rules.as_ref().unwrap().failed.len(), 14);
    for _ in 1..10 { assert_eq!(once(), first); }
}

#[test]
fn a_hundred_small_tests_are_quick() {
    let files: Vec<(String, String)> = (0..10).map(|f| (format!("tests/{f}.test.ts"), format!("{HEAD}import {{ guns }} from \"../logic/rules.ts\";\nfor (let i = 0; i < 10; i++) test(`t${{i}}`, () => assert.equal(guns(), 55));"))).collect();
    let mut all = vec![("logic/rules.ts", RULES), ("data/guns.csv", "name,damage\nrifle,55\n")];
    all.extend(files.iter().map(|(a, b)| (a.as_str(), b.as_str())));
    let r = Temp::new(&all).run(&[]);
    println!("100 small tests took {:.3} seconds", r.seconds);
    assert!(r.ok && r.count() == 100);
    if !cfg!(debug_assertions) { assert!(r.seconds < 2.0, "{}", r.seconds); }
}
