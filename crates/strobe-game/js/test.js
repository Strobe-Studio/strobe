// What a rule test can import: the few names of node:test, node:assert and node:fs that Strobe brings itself, and
// "strobe/test". It runs in a test's own engine. src/quick.rs loads it and says in TEST_MODULES which names there are.

const NO_GAME = "There is no game in a rule test. Use a play script.";
// What of "strobe" works without a scene.
const FREE = ["table", "data", "random", "gameMath", "save"];
/** The most letters of one value in an answer. An answer has two of them. */
const MOST = 80;
/** The most games of one `many`. */
const MOST_GAMES = 1000000;
const has = Object.hasOwn;
const isObject = (v) => typeof v === "object" && v !== null;

// Showing values.

const cut = (text, most = MOST) => (text.length > most ? `${text.slice(0, most - 1)}…` : text).toWellFormed();
const isWord = (key) => /^[\p{L}_$][\p{L}\p{N}_$]*$/u.test(key);
function kindOf(v) {
  const p = Object.getPrototypeOf(v);
  if (p === null) return "without a prototype ";
  return p === Object.prototype || p === Array.prototype ? "" : `${p.constructor?.name || "something"} `;
}
/** A value as code would say it, only as much of it as will be seen. */
function write(v, around) {
  if (typeof v === "string") return JSON.stringify(v.length > 4 * MOST ? v.slice(0, 4 * MOST) : v);
  if (typeof v === "function") return `${/^class\b/.test(Function.prototype.toString.call(v)) ? "class" : "function"} ${v.name || "without a name"}`;
  if (typeof v === "bigint") return `${v}n`;
  if (!isObject(v)) return Object.is(v, -0) ? "-0" : String(v);
  if (around.includes(v)) return "[itself]";
  if (v instanceof Date) return `Date ${Number.isNaN(v.getTime()) ? "that is none" : v.toISOString()}`;
  if (v instanceof RegExp) return String(v);
  if (v instanceof Error) return String(v);
  if (v instanceof Number || v instanceof String || v instanceof Boolean) return `${kindOf(v)}${write(v.valueOf(), around)}`;
  const inside = [...around, v], out = [];
  let long = 0;
  const add = (text) => { out.push(text); return (long += text.length + 2) <= MOST; };
  const list = Array.isArray(v) || ArrayBuffer.isView(v);
  if (list) { for (let i = 0; i < v.length; i++) if (!add(i in v ? write(v[i], inside) : "nothing")) break; }
  else if (v instanceof Map) { for (const [k, one] of v) if (!add(`${write(k, inside)} => ${write(one, inside)}`)) break; }
  else if (v instanceof Set) { for (const one of v) if (!add(write(one, inside))) break; }
  else for (const key of keysOf(v)) if (!add(`${typeof key === "symbol" ? `[${String(key)}]` : isWord(key) ? key : JSON.stringify(key)}: ${write(v[key], inside)}`)) break;
  return `${kindOf(v)}${list ? `[${out.join(", ")}]` : `{${out.length ? ` ${out.join(", ")} ` : ""}}`}`;
}
function show(v) { try { return cut(write(v, [])); } catch { return "something that cannot be shown"; } }
/** Two values that are not the same, as text in which that can be seen. */
function both(expected, came) {
  if (typeof expected === "string" && typeof came === "string") {
    let same = 0;
    while (same < expected.length && expected[same] === came[same]) same++;
    // Of long ones, the piece where they part.
    if (same > MOST / 2) { const from = same - 20; [expected, came] = [expected, came].map((s) => `…${s.slice(from)}`); }
  }
  const [a, b] = [show(expected), show(came)];
  return { expected: a, came: a === b ? `${cut(b, MOST - 30)}, which is another one` : b };
}

// Comparing, as node:assert/strict does.

/** Its own keys that can be listed, symbols too. */
const keysOf = (v) => [...Object.keys(v), ...Object.getOwnPropertySymbols(v).filter((s) => Object.prototype.propertyIsEnumerable.call(v, s))];
const BOXES = [Number, String, Boolean, BigInt, Symbol];

/** The first place where two values differ, { at, expected, came } in words, or null. */
function differ(came, want, at = "", ring = { n: 0, came: new Map(), want: new Map() }) {
  if (Object.is(came, want)) return null;
  const here = (more = "", texts = both(want, came)) => ({ at: at + more, ...texts });
  if (!isObject(came) || !isObject(want)) return here();
  if (Object.getPrototypeOf(came) !== Object.getPrototypeOf(want) || Array.isArray(came) !== Array.isArray(want)) return here();
  if (Object.prototype.toString.call(came) !== Object.prototype.toString.call(want)) return here();
  for (const Kind of [WeakMap, WeakSet, Promise]) if (came instanceof Kind || want instanceof Kind) return here();
  for (const Kind of [Date, RegExp, Error, Map, Set, ArrayBuffer, ...BOXES]) if (came instanceof Kind !== want instanceof Kind) return here();
  // Things that hold themselves are the same when the way back is as long in both.
  const [a, b] = [ring.came.get(came), ring.want.get(want)];
  if (a !== undefined && b !== undefined) return a === b ? null : here();
  ring.n++;
  ring.came.set(came, ring.n);
  ring.want.set(want, ring.n);
  const found = inside(came, want, at, ring, here);
  ring.came.delete(came);
  ring.want.delete(want);
  return found;
}

function inside(came, want, at, ring, here) {
  const part = (more, a, b) => differ(a, b, at + more, ring);
  if (came instanceof Date && !Object.is(came.getTime(), want.getTime())) return here();
  if (came instanceof RegExp) {
    if (String(came) !== String(want)) return here();
    if (came.lastIndex !== want.lastIndex) return here(".lastIndex", both(want.lastIndex, came.lastIndex));
  }
  if (came instanceof Error) {
    for (const key of ["name", "message", "cause", "errors"]) {
      if ((key === "cause" || key === "errors") && has(came, key) !== has(want, key)) return here(`.${key}`, sides(want, came, key));
      const found = part(`.${key}`, came[key], want[key]);
      if (found) return found;
    }
  }
  if (BOXES.some((Box) => came instanceof Box) && !Object.is(came.valueOf(), want.valueOf())) return here();
  if (came instanceof ArrayBuffer) { const found = part("", new Uint8Array(came), new Uint8Array(want)); if (found) return found; }
  if (came instanceof Set || came instanceof Map) {
    if (came.size !== want.size) return here(".size", both(want.size, came.size));
    const found = came instanceof Set ? members(came, want, here, ring) : entries(came, want, at, here, ring);
    if (found) return found;
  }
  const [mine, theirs] = [came, want].map((v) => new Set(keysOf(v)));
  for (const key of new Set([...theirs, ...mine])) {
    const way = typeof key === "symbol" ? `[${String(key)}]` : /^\d+$/.test(key) ? `[${key}]` : isWord(key) ? `.${key}` : `[${JSON.stringify(key)}]`;
    if (!mine.has(key) || !theirs.has(key)) return here(way, { expected: theirs.has(key) ? show(want[key]) : "nothing", came: mine.has(key) ? show(came[key]) : "nothing" });
    const found = part(way, came[key], want[key]);
    if (found) return found;
  }
  // Only holes at the end are left.
  return Array.isArray(came) && came.length !== want.length ? here(".length", both(want.length, came.length)) : null;
}
const sides = (want, came, key) => { const [expected, was] = [want, came].map((v) => (has(v, key) ? show(v[key]) : "nothing")); return { expected, came: was }; };

/** Takes one that is the same out of a list. */
function take(list, same) { const i = list.findIndex(same); if (i >= 0) list.splice(i, 1); return i >= 0; }
function members(came, want, here, ring) {
  const left = [...came].filter((v) => isObject(v) && !want.has(v));
  for (const v of want) if (!came.has(v) && !(isObject(v) && take(left, (o) => !differ(o, v, "", ring)))) return here("", { expected: `${show(v)} in it`, came: show(came) });
  return null;
}
function entries(came, want, at, here, ring) {
  const left = [...came].filter(([k]) => isObject(k));
  for (const [key, value] of want) {
    if (isObject(key)) {
      if (!take(left, ([k, v]) => !differ(k, key, "", ring) && !differ(v, value, "", ring))) return here("", { expected: cut(`${show(key)} => ${show(value)}`), came: show(came) });
    } else {
      const way = `.get(${show(key)})`;
      if (!came.has(key)) return here(way, { expected: show(value), came: "nothing" });
      const found = differ(came.get(key), value, at + way, ring);
      if (found) return found;
    }
  }
  return null;
}

// Assertions.

class AssertionError extends Error {
  constructor(says, more = {}) {
    super(says);
    this.code = "ERR_ASSERTION";
    Object.assign(this, more);
  }
}
Object.defineProperty(AssertionError.prototype, "name", { value: "AssertionError", writable: true, configurable: true });
/** What an answer says of an assertion that failed, by the error. */
const words = new WeakMap();

/** Fails. `message` is the test's own, `stack` where the call stands if that is not here. */
function fails(operator, texts, message, values = {}, stack) {
  if (message instanceof Error) throw message;
  const { at = "", expected, came } = texts;
  let says = `${at && `at ${at}: `}expected ${expected}, came ${came}`;
  if (message !== undefined) says = `${cut(String(message), 200)}: ${says}`;
  const error = new AssertionError(says, { ...values, operator });
  words.set(error, { expected, came, stack });
  throw error;
}
const needs = (call, args, n) => { if (args.length < n) throw new TypeError(`${call} needs ${n === 1 ? "a value" : "two values: what came and what was expected"}.`); };

function ok(...args) {
  needs("ok", args, 1);
  if (!args[0]) fails("ok", { expected: "something true", came: show(args[0]) }, args[1], { actual: args[0], expected: true });
}
const equality = (name, isSame) => (...args) => {
  needs(name, args, 2);
  const [actual, expected, message] = args, found = isSame(actual, expected);
  if (found) fails(name, found, message, { actual, expected });
};
const inequality = (name, isSame) => (...args) => {
  needs(name, args, 2);
  const [actual, expected, message] = args;
  if (!isSame(actual, expected)) fails(name, { expected: `anything but ${show(expected)}`, came: show(actual) }, message, { actual, expected });
};
const one = (came, want) => (Object.is(came, want) ? null : both(want, came));
const deep = (came, want) => differ(came, want);
const matching = (name, wanted) => (text, how, message) => {
  if (!(how instanceof RegExp)) throw new TypeError(`${name} takes a regular expression as its second value, not ${show(how)}.`);
  if ((typeof text === "string" && how.exec(text) !== null) !== wanted || typeof text !== "string") fails(name, { expected: `${wanted ? "something like" : "nothing like"} ${show(how)}`, came: show(text) }, message, { actual: text, expected: how });
};

const thrown = (error) => { try { return error instanceof Error ? cut(String(error), 120) : show(error); } catch { return "something that cannot be shown"; } };
/** Whether an error is the one that throws and rejects ask for. */
function suits(name, error, want, message, stack) {
  const no = (expected, came = thrown(error), at = "") => fails(name, { at, expected, came }, message, { actual: error, expected: want }, stack);
  if (want === undefined) return;
  if (want instanceof RegExp) { if (want.exec(String(error)) === null) no(`an error like ${show(want)}`); return; }
  if (typeof want === "function") {
    if (want.prototype !== undefined && error instanceof want) return;
    if (want === Error || Object.prototype.isPrototypeOf.call(Error, want)) no(`an error of ${want.name}`);
    const answer = want.call({}, error);
    if (answer !== true) no("true from the function that looks at the error", `${show(answer)} for ${thrown(error)}`);
    return;
  }
  if (!isObject(want)) throw new TypeError(`${name} takes a class, a regular expression, a function or an object, not ${show(want)}.`);
  const keys = new Set([...Object.keys(want), ...(want instanceof Error ? ["name", "message"] : [])]);
  if (!keys.size) throw new TypeError(`${name} takes an object with something in it.`);
  if (!isObject(error) && typeof error !== "function") no(`an error with ${show(want)}`);
  for (const key of keys) {
    if (typeof error[key] === "string" && want[key] instanceof RegExp) { if (want[key].exec(error[key]) === null) no(`something like ${show(want[key])}`, show(error[key]), `.${key}`); continue; }
    if (!(key in error)) no(show(want[key]), "nothing", `.${key}`);
    const found = differ(error[key], want[key], `.${key}`);
    if (found) no(found.expected, found.came, found.at);
  }
}
/** With only two values, a text as the second one is the message. */
const asked = (want, message) => (typeof want === "string" ? [undefined, want] : [want, message]);

function throws(fn, want, message) {
  if (typeof fn !== "function") throw new TypeError(`throws takes a function, not ${show(fn)}. Write () => in front of the call.`);
  [want, message] = asked(want, message);
  let error;
  try { fn(); } catch (e) { error = [e]; }
  if (!error) fails("throws", { expected: want === undefined ? "an error" : `an error: ${show(want)}`, came: "none" }, message, { expected: want });
  suits("throws", error[0], want, message);
}
function doesNotThrow(fn, want, message) {
  if (typeof fn !== "function") throw new TypeError(`doesNotThrow takes a function, not ${show(fn)}. Write () => in front of the call.`);
  [want, message] = asked(want, message);
  let error;
  try { fn(); } catch (e) { error = [e]; }
  if (error) fails("doesNotThrow", { expected: "no error", came: thrown(error[0]) }, message, { actual: error[0], expected: want });
}
function rejects(what, want, message) {
  // Behind an await nobody knows any more who called.
  const { stack } = new Error();
  return (async () => {
    if (typeof what === "function") what = what();
    if (typeof what?.then !== "function") throw new TypeError(`rejects takes a promise, or a function that gives one, not ${show(what)}.`);
    [want, message] = asked(want, message);
    let error;
    try { await what; } catch (e) { error = [e]; }
    if (!error) fails("rejects", { expected: want === undefined ? "an error" : `an error: ${show(want)}`, came: "none" }, message, { expected: want }, stack);
    suits("rejects", error[0], want, message, stack);
  })();
}
function fail(message = "failed") {
  if (message instanceof Error) throw message;
  const error = new AssertionError(String(message), { operator: "fail" });
  words.set(error, {});
  throw error;
}
function near(actual, expected, by = 0.001, message) {
  for (const n of [expected, by]) if (typeof n !== "number" || Number.isNaN(n)) throw new TypeError(`near takes numbers, such as near(x, 0.5, 0.01), not ${show(n)}.`);
  if (typeof actual !== "number" || !(actual === expected || Math.abs(actual - expected) <= by)) fails("near", { expected: `${show(expected)} or at most ${show(by)} beside it`, came: show(actual) }, message, { actual, expected });
}

const ASSERT = {
  ok, fail, throws, doesNotThrow, rejects,
  equal: equality("equal", one), strictEqual: equality("strictEqual", one), notEqual: inequality("notEqual", one),
  deepEqual: equality("deepEqual", deep), deepStrictEqual: equality("deepStrictEqual", deep), notDeepEqual: inequality("notDeepEqual", deep),
  match: matching("match", true), doesNotMatch: matching("doesNotMatch", false),
};

// Addresses of files, counted from the project's folder.

/** Those that `..` led out of the project. */
const outside = new WeakSet();
class URL {
  #path; #rest;
  constructor(to, base) {
    const text = String(to), whole = /^([a-z][a-z0-9+.-]*):(.*)$/is.exec(text);
    if (whole && whole[1].toLowerCase() !== "file") throw new TypeError(`Only file: addresses are here, not ${show(text)}.`);
    let from = [];
    if (!whole) {
      if (base === undefined) throw new TypeError(`${show(text)} is no whole address. Write new URL(${show(text)}, import.meta.url).`);
      const b = base instanceof URL ? base : new URL(base);
      if (outside.has(b)) outside.add(this);
      from = b.pathname.split("/").slice(1);
    }
    const [, way, rest] = /^([^?#]*)(.*)$/s.exec(whole ? whole[2].replace(/^\/\/(localhost(?=\/))?/i, "") : text);
    this.#rest = rest;
    if (way || whole) {
      if (whole || way.startsWith("/")) from = []; else from.pop();
      const parts = way.replaceAll("\\", "/").split("/");
      if (whole || way.startsWith("/")) { if (parts[0] === "") parts.shift(); }
      parts.forEach((part, i) => {
        const last = i === parts.length - 1, plain = part.replace(/%2e/gi, ".");
        if (plain === "..") { if (from.length) from.pop(); else outside.add(this); if (last) from.push(""); }
        else if (plain === ".") { if (last) from.push(""); }
        else from.push(part.toWellFormed().replace(/%(?![0-9a-f]{2})|[^\x21\x24-\x3b\x3d\x40-\x5d\x5f\x61-\x7a\x7c\x7e]/giu, (c) => (c === "%" ? c : encodeURIComponent(c))));
      });
    }
    this.#path = `/${from.join("/")}`;
  }
  get protocol() { return "file:"; }
  get host() { return ""; }
  get hostname() { return ""; }
  get origin() { return "null"; }
  get pathname() { return this.#path; }
  get search() { const found = /^\?[^#]+/.exec(this.#rest); return found ? found[0] : ""; }
  get hash() { const found = /#.+$/s.exec(this.#rest); return found ? found[0] : ""; }
  get href() { return `file://${this.#path}${this.#rest}`; }
  toString() { return this.href; }
  toJSON() { return this.href; }
}

/** `host` has text(path), which answers in JSON with { ok } or { error }, and names, the exports of each module. `api` is what "strobe" gives to a game. */
export function tests(host, api) {
  globalThis.URL = URL;
  // More of a stack than ten calls, so that the test's own line is in it.
  Error.stackTraceLimit = 60;

  const listed = (module) => host.names[module].filter((n) => n !== "default").join(", ");
  /** Something that says so when it is asked for what is not there. */
  const guard = (what, module, who = `${module}'s `) => new Proxy(what, {
    get(o, key) {
      if (typeof key === "symbol" || key in o || key === "then" || key === "toJSON") return o[key];
      throw new Error(`${who}${key} is not here. These are: ${listed(module)}.`);
    },
  });

  // Tests. All are only noted, and one of them is run.

  const suite = (name, around, options) => ({ name, around, ...options, before: [], after: [], beforeEach: [], afterEach: [] });
  const top = suite("", null, {});
  const all = [];
  let now = top, running = false;

  /** The name, options and function of a call, in the ways that Node takes them. */
  function read(call, args, more) {
    const name = typeof args[0] === "string" ? args.shift() : undefined;
    const options = isObject(args[0]) ? args.shift() : {}, fn = args.shift();
    for (const key of Object.keys(options)) if (!["skip", "only", "timeout"].includes(key)) throw new Error(`${call} takes skip, only and timeout, not ${key}.`);
    const { timeout } = options;
    if (timeout !== undefined && !(typeof timeout === "number" && timeout > 0)) throw new Error(`timeout takes milliseconds, not ${show(timeout)}.`);
    const set = { skip: !!options.skip, only: !!options.only, timeout: timeout && Math.min(timeout, 1e9), ...more };
    // Without a function there is nothing to run.
    if (fn === undefined) set.skip = true;
    else if (typeof fn !== "function") throw new Error(`${call} takes a name and a function, not ${show(fn)}.`);
    return [cut(name ?? (fn?.name || "a test without a name"), 200), set, fn];
  }
  const outsideOf = (call) => { if (running) throw new Error(`${call} cannot be called inside a test. Use describe to put tests together.`); };
  const noting = (call, more) => (...args) => {
    outsideOf(call);
    const [name, set, fn] = read(call, args, more);
    if (set.only) for (let s = now; s; s = s.around) s.holdsOnly = true;
    all.push({ name, fn, around: now, ...set, stack: new Error().stack });
    // Whoever waits for it goes on at once.
    return Promise.resolve();
  };
  const describing = (more) => (...args) => {
    outsideOf("describe");
    const [name, set, fn] = read("describe", args, more);
    if (set.only) for (let s = now; s; s = s.around) s.holdsOnly = true;
    const before = now;
    now = suite(name, before, set);
    try {
      if (fn?.() instanceof Promise) throw new Error("describe takes a function without async. What has to wait goes into before.");
    } finally { now = before; }
    return Promise.resolve();
  };
  const hook = (when) => (fn) => {
    outsideOf(when);
    if (typeof fn !== "function") throw new Error(`${when} takes a function, not ${show(fn)}.`);
    now[when].push(fn);
  };
  /** One test that is a game played `count` times, with the seeds from 1 on. */
  const many = (...args) => {
    const [name, count] = args;
    if (typeof name !== "string") throw new Error(`many takes a name first, such as many("every battle ends", 300, (seed) => { … }), not ${show(name)}.`);
    if (!Number.isInteger(count) || count < 1 || count > MOST_GAMES) throw new Error(`many takes how many games as its second value, a whole number from 1 to ${MOST_GAMES}, not ${show(count)}.`);
    return noting("many", { games: count })(name, ...args.slice(2));
  };
  const ways = (make) => Object.assign(make(), { skip: make({ skip: true }), only: make({ only: true }) });
  const it = guard(ways((more) => noting("it", more)), "node:test", "node:test's it.");
  const describe = guard(ways(describing), "node:test", "node:test's describe.");
  const test = ways((more) => noting("test", more));
  const hooks = Object.fromEntries(["before", "after", "beforeEach", "afterEach"].map((when) => [when, hook(when)]));
  const testing = guard(Object.assign(test, { test, it, describe, ...hooks }), "node:test");

  const assert = guard(Object.assign((...args) => { needs("assert", args, 1); ok(...args); }, ASSERT), "node:assert");
  const asserting = { default: assert, ...ASSERT };

  function readFileSync(path, how) {
    const encoding = isObject(how) ? how.encoding : how;
    if (!["utf8", "utf-8"].includes(encoding)) throw new Error("readFileSync gives only text here. Write readFileSync(path, \"utf8\").");
    if (!(path instanceof URL) && typeof path !== "string") throw new TypeError(`readFileSync takes a path or a URL, not ${show(path)}.`);
    const parts = [], from = path instanceof URL ? decodeURIComponent(path.pathname) : path;
    let out = outside.has(path);
    for (const part of from.split("/")) if (part === "..") { if (!parts.length) out = true; parts.pop(); } else if (part && part !== ".") parts.push(part);
    if (out) throw new Error(`${show(String(path))} is outside the project. A test reads only the project's files.`);
    const answer = JSON.parse(host.text(parts.join("/")));
    if (answer.error !== undefined) throw Object.assign(new Error(answer.error), answer.missing ? { code: "ENOENT" } : {});
    return answer.ok;
  }

  // Of "strobe", what needs a game says that there is none. The classes can be named, so files that hold one load.
  const none = () => { throw new Error(NO_GAME); };
  const noGame = new Proxy(none, { get: none, set: none, has: none, apply: none, construct: none });
  class Clip { constructor() { none(); } }
  class Scene extends Clip {}
  const strobe = Object.fromEntries(Object.keys(api).map((name) => [name, FREE.includes(name) ? api[name] : noGame]));

  /** An error in JSON, for src/quick.rs. */
  function tell(error) {
    try {
      const known = isObject(error) ? words.get(error) : undefined;
      if (known) return JSON.stringify({ says: error.message.toWellFormed(), expected: known.expected, came: known.came, stack: known.stack ?? String(error.stack), assertion: true });
      if (error instanceof Error) return JSON.stringify({ says: cut(String(error.message || error.name), 400), stack: String(error.stack) });
      return JSON.stringify({ says: `threw ${show(error)}`, stack: "" });
    } catch { return JSON.stringify({ says: "An error that cannot be shown.", stack: "" }); }
  }

  const around = (t) => { const out = []; for (let s = t.around; s; s = s.around) out.unshift(s); return out; };
  const nameOf = (t) => [...around(t).slice(1), t].map((s) => s.name).join(" > ");
  function list() {
    return JSON.stringify(all.map((t) => {
      const suites = around(t);
      return {
        name: nameOf(t), stack: t.stack, skip: t.skip || suites.some((s) => s.skip),
        // In a describe.only everything counts, unless something in it says only once more.
        only: t.only || suites.some((s) => s.only && !s.holdsOnly),
        timeout: t.timeout ?? suites.findLast((s) => s.timeout !== undefined)?.timeout,
        games: t.games,
      };
    }));
  }
  /** Runs one test with all that belongs around it. Gives the first error in JSON, or empty text. Of `many` it is one game,
   * that with this seed, as if it were a test of its own. */
  async function run(index, name, seed) {
    const t = all[index];
    if (!t || nameOf(t) !== name) return tell(new Error("The tests of this file are others when it is loaded again. They must not depend on the time."));
    running = true;
    if (seed !== undefined) api.random.seed = seed;
    const suites = around(t);
    let failed = null;
    const each = async (list) => { for (const fn of list) try { await fn(); } catch (e) { failed ??= [e]; return false; } return true; };
    // What cleans up runs also after a failure, and the first failure is the one that is told.
    if (await each(suites.flatMap((s) => s.before))) {
      if (await each(suites.flatMap((s) => s.beforeEach))) await each([() => t.fn(seed ?? guard({ name: t.name }, "node:test", "What a test is given has only its name: "))]);
      await each(suites.toReversed().flatMap((s) => s.afterEach));
    }
    await each(suites.toReversed().flatMap((s) => s.after));
    return failed ? tell(failed[0]) : "";
  }

  const modules = {
    strobe: { ...strobe, Clip, Scene },
    "strobe/test": { near, many },
    "node:test": { default: testing, test: testing, it, describe, ...hooks },
    "node:assert": asserting, "node:assert/strict": asserting,
    "node:fs": { readFileSync },
  };
  return { modules, list, run, tell };
}
