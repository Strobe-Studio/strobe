// What `import … from "strobe"` gives to a game's code, and the calls into that code. It runs in every engine: all it
// can do comes from `host`, which src/host.rs describes. The places, frames and settings are in Rust. Here are only the
// objects, and in them what the game's own code keeps.

// The numbers of Prop in src/node.rs, in its order.
const PROPS = ["x", "y", "w", "h", "scale", "turn", "alpha", "visible", "depth", "frame", "playing", "off", "col", "row", "high", "facing", "walking"];
const YES_NO = ["visible", "playing", "off", "walking"];
// Those that only a clip on a map has.
const ON_MAP = ["col", "row", "high", "facing", "walking"];
// The numbers of "facing".
const SIDES = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"];
// Setting these changes nothing about what is inside or beside a clip.
const QUIET = ["x", "y", "turn", "alpha", "col", "row", "high"];
// Those that come from the pointer. A clip reacts to it while its code wants one of them.
const POINTER = ["over", "out", "release", "press"];
/** The method for an event: "press" and onPress. */
const method = (event) => `on${event[0].toUpperCase()}${event.slice(1)}`;
// What add takes besides name, pivot and set. The size first: w and h win over scale.
const PLACES = ["scale", "w", "h", "x", "y", "turn", "alpha", "visible", "depth"];
// What "to" moves besides the clip's own numbers.
const MOVED = ["x", "y", "w", "h", "scale", "turn", "alpha"];
/** Whether two moves of these would be at the same number. A scale is a width and a height. */
const meets = (a, b) => a === b || (a === "scale" && (b === "w" || b === "h")) || (b === "scale" && (a === "w" || a === "h"));

// How a move goes, from 0..1 to 0..1. The first four are those of the timeline, in tween.rs of strobe-player.
const EASES = { linear: (t) => t, in: (t) => t * t, out: (t) => t * (2 - t), smooth: (t) => t * t * (3 - 2 * t) };
EASES["in-out"] = EASES.smooth;
/** The same curve backwards, and both one after the other. */
function eases(name, out) {
  const into = (t) => 1 - out(1 - t);
  EASES[`in-${name}`] = into;
  EASES[`out-${name}`] = out;
  EASES[`in-out-${name}`] = (t) => (t < 0.5 ? into(2 * t) / 2 : (1 + out(2 * t - 1)) / 2);
}
// A tenth too far, and back.
eases("back", (t) => 1 + (t - 1) ** 2 * (2.70158 * (t - 1) + 1.70158));
// It falls, and jumps three times, each half as long as the one before.
eases("bounce", (t) => {
  for (const [end, middle, high] of [[4, 0, 0], [8, 6, 0.75], [10, 9, 0.9375], [11, 10.5, 0.984375]]) if (t * 11 < end) return 7.5625 * (t - middle / 11) ** 2 + high;
  return 1;
});
/** Less than this part of a step is only rounding. */
const NEAR = 1e-6;

// The first line of the game's own code in an error's stack: "library/Ball.ts:12".
const place = (stack) => {
  const found = /(?:strobe:|(?=(?:library|scenes|logic)\/))([^\n:]+?)(?:\.[tj]s)?:(\d+):\d+/.exec(stack ?? "");
  return found ? `${found[1]}.ts:${found[2]}` : "";
};
const show = (value) => (typeof value === "string" ? JSON.stringify(value) : value === null || typeof value !== "object" ? String(value) : "an object");
const has = Object.hasOwn;

/** Whole numbers of 32 bits in an order that looks like chance: sfc32, begun by splitmix32. Both are in the public domain. */
function chance(seed) {
  const first = () => {
    seed = (seed + 0x9e3779b9) | 0;
    let t = Math.imul(seed ^ (seed >>> 16), 0x21f0aaad);
    t = Math.imul(t ^ (t >>> 15), 0x735a2d97);
    return t ^ (t >>> 15);
  };
  let a = first(), b = first(), c = first(), d = first();
  return () => {
    const t = (a + b + d) | 0;
    d = (d + 1) | 0;
    a = b ^ (b >>> 9);
    b = (c + (c << 3)) | 0;
    c = (((c << 21) | (c >>> 11)) + t) | 0;
    return t >>> 0;
  };
}

/** Something frozen that says so when somebody wants to change it. */
const kept = (what, says) => {
  const no = () => { throw new Error(`A table does not change while playing. ${says}`); };
  return new Proxy(Object.freeze(what), { set: no, deleteProperty: no });
};
/** The rows of a file in data/. The first column finds them. Each becomes an object when it is first asked for, since a
 * large table is read much faster than its objects are made. */
class Table {
  #names; #cells; #made; #keys; #list; #rows;
  constructor({ names, rows, formulas }) {
    for (const [row, column] of formulas) rows[row][column] = NaN;
    this.#names = names;
    this.#cells = rows;
    this.#made = [];
    Object.freeze(this);
  }
  #row(i) {
    if (this.#made[i]) return this.#made[i];
    const row = {}, cells = this.#cells[i];
    this.#names.forEach((name, n) => {
      // Set in the ordinary way, this one would be no column.
      if (name === "__proto__") Object.defineProperty(row, name, { value: cells[n], enumerable: true });
      else if (name) row[name] = cells[n];
    });
    return (this.#made[i] = kept(row, "Copy the row: { ...row }."));
  }
  #all() { return (this.#list ??= this.#cells.map((_, i) => this.#row(i))); }
  /** Where the row of each key is. Of two that are called the same, the first one counts. */
  #index() {
    const keys = new Map();
    this.#cells.forEach(([key], i) => { if (key !== null && !Number.isNaN(key) && !keys.has(String(key))) keys.set(String(key), i); });
    return keys;
  }
  get rows() { return (this.#rows ??= kept([...this.#all()], "Copy the list: [...table.rows].")); }
  get length() { return this.#cells.length; }
  get(name) {
    const at = (this.#keys ??= this.#index()).get(String(name));
    return at === undefined ? undefined : this.#row(at);
  }
  find(fits) { return this.#all().find(asks("find", fits)); }
  filter(fits) { return this.#all().filter(asks("filter", fits)); }
  [Symbol.iterator]() { return this.#all()[Symbol.iterator](); }
}
Object.freeze(Table.prototype);
const asks = (call, fits) => {
  if (typeof fits !== "function") throw new Error(`${call} takes a function such as (row) => row.price < 10, not ${show(fits)}.`);
  return fits;
};
/** Freezes something with all that is in it. */
function freeze(what) {
  if (typeof what === "object" && what !== null) { Object.values(what).forEach(freeze); Object.freeze(what); }
  return what;
}

/**
 * `host` has data, which the first scene is given, or nothing, seed, where chance begins, or nothing for the clock, num(id, prop), setNum(id, prop, value), ask(json), step(), search(json, rule), say(kind, text, where), classOf(file), and begin(),
 * which is called before each piece of a step: an engine that stops endless loops counts from there. What the game's code
 * sets off in the middle of its own counts as part of that.
 */
export function strobe(host) {
  /** The object of every instance, from "new" to "gone". */
  const objects = new Map();
  /** What the next object to be made is for. Only the library sets it, so nobody else can make one. */
  let making = null;
  /** Goes up when a name may lead to another instance than before, or a setting may have another value. */
  let stamp = 0;
  /** Places and sentences that were told, each once. */
  const told = new Set();
  /** What the library knows of an object. */
  let mine;

  const ask = (what) => {
    const answer = JSON.parse(host.ask(JSON.stringify(what)));
    if (answer.stirred) stir();
    if (answer.error !== undefined) throw new Error(answer.error);
    return answer.ok;
  };

  /** Something has come to the stage or gone from it in the middle of a step. Its news comes with the next one. */
  function stir() {
    const { went, came } = ask({ do: "changes" });
    for (const id of went) { const o = objects.get(id); if (o) mine(o).away = true; }
    for (const [holder, name] of came) { const o = objects.get(holder); if (o) give(o, name, instance(name)); }
  }

  /** Does something with an instance. With one that is gone it does nothing. */
  function act(m, what) {
    if (m.last) return undefined;
    stamp++;
    return ask({ ...what, id: m.id });
  }

  /** Answers that stay the same until something changes. */
  function known(m, kind, name) {
    if (m.stamp !== stamp) { m.stamp = stamp; m.child = new Map(); m.value = new Map(); }
    const all = m[kind];
    if (!all.has(name)) all.set(name, ask({ do: kind, id: m.id, name }));
    return all.get(name);
  }

  /** A number or yes or no that a clip can have, or an error. */
  function fits(name, value) {
    if (YES_NO.includes(name)) {
      if (typeof value !== "boolean") throw new Error(`${name} takes true or false, not ${show(value)}.`);
    } else if (typeof value !== "number") throw new Error(`${name} takes a number, not ${show(value)}.`);
    else if (!Number.isFinite(value)) wrongNumber(name, value);
  }

  function set(m, name, prop, value) {
    if (m.last) return;
    // Most are plain numbers, and this runs for every clip in every step.
    if (typeof value !== "number" || !Number.isFinite(value) || YES_NO.includes(name)) {
      if (name === "depth" && value === null) { act(m, { do: "clear_depth" }); return; }
      fits(name, value);
    }
    const answer = host.setNum(m.id, prop, Number(value));
    if (!QUIET.includes(name)) stamp++;
    if (answer === 1) stir();
    if (answer === 2) ask({ do: "set", id: m.id, prop, value: Number(value) });
  }

  function wrongNumber(name, value) {
    const at = place(new Error().stack);
    throw new Error(`${name} became ${value}${at && ` in ${at}`}.`);
  }

  // The getters for settings and named instances. All objects share them.
  const instances = new Map(), settings = new Map(), ours = new Set();
  function shared(all, name, make) {
    let one = all.get(name);
    if (!one) { one = { ...make(), configurable: true, enumerable: false }; all.set(name, one); ours.add(one.get); }
    return one;
  }
  const instance = (name) => shared(instances, name, () => ({
    get() { const m = mine(this), id = m.last ? null : known(m, "child", name); return id === null ? undefined : objectOf(id); },
  }));
  /** Its place on the map that it stands on. Each has these for as long as it stands there. */
  const standing = new Map();
  for (const name of ON_MAP) {
    const prop = PROPS.indexOf(name), num = (o) => { const m = mine(o); return m.last ? m.last.nums[prop] : host.num(m.id, prop); };
    shared(standing, name, () => {
      if (name === "facing") return {
        get() { return SIDES[num(this)]; },
        set(value) {
          if (!SIDES.includes(value)) throw new Error(`facing takes ${SIDES.join(", ")}, not ${show(value)}.`);
          set(mine(this), name, prop, SIDES.indexOf(value));
        },
      };
      return { get() { return name === "walking" ? num(this) !== 0 : num(this); }, set(value) { set(mine(this), name, prop, value); } };
    });
  }
  /** What to send of a value for a setting. */
  function plain(name, value) {
    if (typeof value === "number" && !Number.isFinite(value)) wrongNumber(name, value);
    // No setting takes one of these, and the answer says so.
    return typeof value === "function" || (typeof value === "object" && value !== null) ? (Array.isArray(value) ? [] : {}) : value;
  }
  const setting = (name) => shared(settings, name, () => ({
    get() { const m = mine(this); return m.last ? m.last.values[name] : known(m, "value", name); },
    set(value) { act(mine(this), { do: "set_value", name, value: plain(name, value) }); },
  }));
  /** What the class itself calls so wins, and so do the names of Clip. */
  const give = (o, name, how) => { if (isFree(o, name)) Object.defineProperty(o, name, how); };
  /** Whether nothing has this name. A field without a value only says its type. */
  function isFree(o, name) {
    const own = Object.getOwnPropertyDescriptor(o, name);
    return own ? "value" in own && own.value === undefined : !(name in o);
  }

  const from = (what, call) => {
    if (typeof what === "string") return { label: what };
    if (typeof what === "number" && Number.isFinite(what)) return { frame: what };
    throw new Error(`${call} takes a label or a frame, not ${show(what)}.`);
  };

  /** Where a clip is in the scene: six numbers that lead there from its own coordinates, and its middle. */
  const wayOf = (m) => (m.last ? m.last.place : ask({ do: "way", id: m.id }));
  const two = (call, x, y) => { for (const v of [x, y]) if (!Number.isFinite(v)) throw new Error(`${call} takes two numbers, not ${show(v)}.`); };

  function addTo(o, clip, options, at) {
    const m = mine(o);
    if (m.last) throw new Error("This clip is gone, so nothing can be added to it.");
    if (typeof clip !== "string") throw new Error(`add takes the name of a clip, not ${show(clip)}.`);
    if (typeof options !== "object" || options === null) throw new Error(`add takes { x, y } after the name, not ${show(options)}.`);
    const { name, pivot, set = {} } = options;
    for (const key of Object.keys(options)) {
      if (!PLACES.includes(key) && !["name", "pivot", "set"].includes(key)) throw new Error(`add does not take ${key}. A setting of the clip goes into set: { ${key}: … }.`);
    }
    const nums = [];
    for (const key of PLACES) {
      const value = options[key];
      if (value === undefined || (key === "depth" && value === null)) continue;
      fits(key, value);
      nums.push([PROPS.indexOf(key), Number(value)]);
    }
    if (pivot !== undefined && !(Array.isArray(pivot) && pivot.length === 2 && pivot.every(Number.isFinite))) throw new Error("pivot takes two numbers, such as [0.5, 1] for the middle of the lower edge.");
    if (typeof set !== "object" || set === null) throw new Error(`set takes the clip's settings, such as { label: "Hi" }, not ${show(set)}.`);
    if (name !== undefined) {
      if (typeof name !== "string" || !name) throw new Error(`name takes text, not ${show(name)}.`);
      // The name of one that is not there now is free.
      const how = Object.getOwnPropertyDescriptor(o, name), was = how?.get && how.get === instances.get(name)?.get;
      if (was ? o[name] !== undefined : !isFree(o, name)) throw new Error(`${whoIs(m)} has something called ${name} already. Choose another name.`);
    }
    const ids = act(m, { do: "add", clip, name, pivot, set: Object.fromEntries(Object.entries(set).map(([n, v]) => [n, plain(n, v)])), nums, at });
    const [made] = ids.map((id) => objectOf(id));
    ids.forEach(start);
    return made;
  }

  function removeFrom(m) {
    const went = (act(m, { do: "remove" }) ?? []).map((id) => objects.get(id)).filter(Boolean);
    went.forEach(settle);
    went.forEach(farewell);
  }

  /** Remembers what one that has gone answers with. */
  function settle(o) {
    const m = mine(o);
    m.last ??= ask({ do: "last", id: m.id });
    objects.delete(m.id);
  }

  /** The end of one that was settled: it is told, and all that it listened to and that listened to it is over. */
  function farewell(o) {
    const m = mine(o), last = m.heard?.get("remove") ?? [];
    for (const l of m.heard ? [...m.heard.values()].flat() : []) { l.over = l.event !== "remove"; l.by?.given.delete(l); }
    m.heard = null;
    for (const l of [...m.given]) end(l);
    if (!m.started) return;
    run(o, "onRemove", []);
    for (const l of last) hear(l, o, []);
  }

  // Events. A listener is { event, fn, on, by, over }: "on" is the clip it listens to, "by" the one whose code asked for it.

  function listen(o, event, fn) {
    const m = mine(o);
    if (typeof event !== "string" || !event) throw new Error(`on takes the name of an event, not ${show(event)}.`);
    if (typeof fn !== "function") throw new Error(`on("${event}") takes a function, not ${show(fn)}.`);
    if (m.last) return () => {};
    const l = { event, fn, on: m, by: now?.m ?? null, over: false };
    m.heard ??= new Map();
    // A list that is being gone through stays as it is.
    m.heard.set(event, [...(m.heard.get(event) ?? []), l]);
    l.by?.given.add(l);
    if (POINTER.includes(event)) attend(o);
    return () => end(l);
  }

  function end(l) {
    if (l.over) return;
    l.over = true;
    l.by?.given.delete(l);
    const all = l.on.heard?.get(l.event);
    if (!all) return;
    l.on.heard.set(l.event, all.filter((o) => o !== l));
    const o = objects.get(l.on.id);
    if (o && POINTER.includes(l.event)) attend(o);
  }

  /** Says whether the pointer counts on a clip, when that has changed. */
  function attend(o) {
    const m = mine(o), on = POINTER.some((e) => typeof o[method(e)] === "function" || m.heard?.get(e)?.length);
    if (on === m.attends) return;
    m.attends = on;
    ask({ do: "listen", id: m.id, on });
  }

  /** Calls one that listens, but not for a clip that has gone meanwhile. */
  function hear(l, o, args) {
    if (l.over || (l.by && l.by !== l.on && (l.by.last || l.by.away))) return;
    call(l.by ?? l.on, `on("${l.event}")`, l.fn, o, args);
  }

  /** Tells an event: its method first, then those who listen by now. */
  function emit(o, event, args) {
    const m = mine(o), all = m.heard?.get(event) ?? [];
    run(o, method(event), args);
    for (const l of all) { if (!isThere(o)) return; hear(l, o, args); }
  }

  /** What to call a clip in a sentence. */
  const whoIs = (m) => (m.id === 0 ? "The scene" : m.map ? "The map" : m.file.replace(/^.*\/|\.clip\.(yaml|json)$/gi, ""));

  // Over time. A move is { o, m, by, resolve, parts, whole, at, wait, long, curve, short }: "at" are the steps since it was
  // asked for, "wait" those before it begins and "long" those that it takes. "by" is the clip whose code asked, if another
  // one did. One without parts only waits.

  /** All moves of the scene, in the order in which they were asked for. */
  const moves = [];
  /** Those whose promise comes at the end of this step, and how many of them have had their turn. */
  const due = [];
  let had = 0;
  /** Counts all steps, paused ones too. */
  let tick = 0;
  /** The step is over but for what waits, and whether one of those that are due is on its way. */
  let open = false, coming = false;
  /** In a paused step: those that may move. */
  let awake = null;
  const { setNum } = host;

  /** Something to wait for. Its promise comes with "comes", or never when one of the two clips goes. */
  function waiter(o, more) {
    const m = meOf(o), w = { o, m, by: now && now.m !== m ? now.m : null, resolve: null, value: undefined, ...more };
    w.promise = new Promise((resolve) => { w.resolve = resolve; });
    return w;
  }
  function comes(w, value) {
    w.value = value;
    due.push(w);
    bring();
  }
  /** One comes after the other, so that code can still take away the clip of the next. */
  function bring() {
    if (had === due.length) due.length = had = 0;
    if (!open || coming || !due.length) return;
    coming = true;
    Promise.resolve().then(() => {
      coming = false;
      // Another scene may have opened meanwhile, which forgets them all.
      const w = had < due.length ? due[had++] : null;
      if (w && isIn(w.m) && (!w.by || isIn(w.by))) w.resolve(w.value);
      bring();
    });
  }

  function stepsOf(what, seconds) {
    if (typeof seconds !== "number" || !Number.isFinite(seconds) || seconds < 0) throw new Error(`${what} takes seconds, such as 0.5, not ${show(seconds)}.`);
    return seconds * rate;
  }

  /** Puts something into the list, or does it at once when it takes no time. */
  function begins(j) {
    const { m } = j;
    // What comes after another one goes on from where that ended, which may be between two steps.
    if (open && m.lateAt === tick) j.at = m.late;
    if (j.parts) (m.moves ??= []).push(j);
    try { go(j); } catch (e) { j.over = true; forget(j); throw e; }
    if (!j.over) moves.push(j);
    return j.promise;
  }

  function move(o, call, goal, seconds, options = {}) {
    if (typeof goal !== "object" || goal === null) throw new Error(`${call} takes numbers such as { x: 400 }, not ${show(goal)}.`);
    if (typeof options !== "object" || options === null) throw new Error(`${call} takes { ease, wait, short } after the seconds, not ${show(options)}.`);
    for (const key of Object.keys(options)) if (!["ease", "wait", "short"].includes(key)) throw new Error(`${call} does not take ${key}. It takes ease, wait and short.`);
    const { ease = "out", wait = 0, short = false } = options, own = typeof ease === "function";
    if (!own && !(typeof ease === "string" && has(EASES, ease))) throw new Error(`There is no ease ${show(ease)}. There are ${Object.keys(EASES).join(", ")}, or give a function.`);
    const long = stepsOf(call, seconds), before = stepsOf("wait", wait), m = meOf(o);
    if (m.last) return new Promise(() => {});
    const parts = Object.keys(goal).map((name) => {
      const prop = MOVED.includes(name) ? PROPS.indexOf(name) : -1;
      const is = prop < 0 && name in (m.id === 0 ? Scene : Clip).prototype ? undefined : o[name];
      if (typeof is !== "number") throw new Error(`${call} cannot move ${name}. It moves ${MOVED.join(", ")} and numbers of the clip's own.`);
      fits(name, goal[name]);
      const quiet = QUIET.includes(name);
      return call === "to" ? { name, prop, quiet, start: undefined, way: 0, end: goal[name] } : { name, prop, quiet, start: goal[name], way: 0, end: is };
    });
    // A width or height beside a scale wins, as in add.
    parts.sort((a, b) => (b.name === "scale") - (a.name === "scale"));
    const j = waiter(o, { parts, whole: true, begun: false, over: false, at: 0, wait: before, long, curve: own ? ease : EASES[ease], short, call: null, busy: false });
    // Code of the game may run in it.
    if (own || parts.some((p) => p.prop < 0)) j.call = { m, name: call, fn: own ? ease : j };
    return begins(j);
  }

  /** Brings a move to where it is by now. */
  function go(j) {
    const gone = j.at - j.wait;
    if (gone < -NEAR) return;
    const ends = gone >= j.long - NEAR;
    if (j.parts) {
      if (!j.begun) begun(j);
      let part = 0;
      if (gone > 0 && !ends) {
        part = j.curve(gone / j.long);
        if (typeof part !== "number" || !Number.isFinite(part)) throw new Error(`The ease of a move gave ${show(part)}. It takes a number from 0 to 1 and gives one.`);
      }
      for (const p of j.parts) {
        if (j.over) return;
        if (ends) put(j, p, p.end);
        else if (p.prop >= 0 || (part >= 0 && part <= 1)) put(j, p, p.start + p.way * part);
        // A setting may refuse what is beyond its end. Then it stays where it is for that moment.
        else try { put(j, p, p.start + p.way * part); } catch { /* It is on its way back. */ }
      }
    }
    if (!ends || j.over) return;
    // Of several that end in one step, the last one counts.
    const { m } = j, late = Math.max(0, gone - j.long);
    if (j.at > 0) { m.late = m.lateAt === tick ? Math.min(m.late, late) : late; m.lateAt = tick; }
    finish(j, j.parts ? j.whole : undefined);
  }

  function put(j, p, value) {
    if (p.prop < 0) j.o[p.name] = value;
    else if (!p.quiet || host.setNum(j.m.id, p.prop, value) !== 0) set(j.m, p.name, p.prop, value);
  }

  /** It begins, and takes its numbers from the moves that had them. */
  function begun(j) {
    j.begun = true;
    for (const p of j.parts) {
      p.start ??= j.o[p.name];
      p.way = p.end - p.start;
      if (j.short && p.name === "turn") { p.way %= 360; if (p.way > 180) p.way -= 360; if (p.way < -180) p.way += 360; }
      if (j.m.moves.length > 1) for (const other of [...j.m.moves]) if (other !== j && other.begun) take(other, p.name);
    }
  }

  /** Ends a move for one number. */
  function take(j, name) {
    const left = j.parts.filter((p) => !meets(p.name, name));
    if (left.length === j.parts.length) return;
    [j.parts, j.whole] = [left, false];
    if (!left.length) finish(j, false);
  }

  function finish(j, value) {
    if (j.over) return;
    j.over = true;
    forget(j);
    comes(j, value);
  }
  function forget(j) { const at = j.parts ? j.m.moves.indexOf(j) : -1; if (at >= 0) j.m.moves.splice(at, 1); }

  /** One step of a move, and of those behind it that run no code of the game: they need no clock of their own. */
  function advance(j) {
    pass(j);
    while (at < moves.length && !moves[at].call) pass(moves[at++]);
  }
  function pass(j) {
    const { m, call } = j;
    if (j.over || m.last || m.away || (awake && !awake.has(j.o))) return;
    // The engine has stopped it in the step before.
    if (j.busy) return finish(j, false);
    const before = now, gone = ++j.at - j.wait;
    if (call) { now = call; j.busy = true; }
    try {
      // Most are plain ones on their way, and this runs for each of them in every step. The rest is for go.
      if (call || !j.begun || gone >= j.long - NEAR) go(j);
      else {
        const { parts, curve } = j, part = curve(gone / j.long), id = m.id;
        for (let i = 0; i < parts.length; i++) {
          const p = parts[i], value = p.start + p.way * part;
          if (!p.quiet || setNum(id, p.prop, value) !== 0) set(m, p.name, p.prop, value);
        }
      }
    } catch (e) { fail(e, j.m); finish(j, false); }
    if (call) { now = before; j.busy = false; }
  }

  /** Clears away the moves that are over or whose clip has gone. */
  function sweep() {
    awake = still ? new Set(all) : null;
    let n = 0;
    for (const j of moves) if (!j.over && !j.m.last && !j.m.away) moves[n++] = j;
    moves.length = n;
  }

  /** The next time that an event comes. Those of the step "deaf" are not meant. */
  function nextOf(o, event, deaf, gives) {
    const w = waiter(o);
    const off = listen(o, event, (what) => { if (tick === deaf) return; off(); comes(w, gives ? what : undefined); });
    return w.promise;
  }

  class Clip {
    #me;
    constructor() {
      const m = making;
      making = null;
      if (!m) throw new Error(`Use this.add("${new.target.name}") to make one.`);
      this.#me = m;
      objects.set(m.id, this);
      m.give(this);
    }
    play(what, { once, then } = {}) {
      if (then !== undefined && typeof then !== "string") throw new Error(`then takes a label, not ${show(then)}.`);
      act(this.#me, { do: "play", ...(what === undefined ? {} : from(what, "play")), once: !!once, then });
      this.#me.played = tick;
    }
    stop() { act(this.#me, { do: "stop" }); }
    /** Goes there and stands still. A scene goes to another scene when it has no such label. */
    goto(what, data) { this.#me.played = tick; if (act(this.#me, { do: "goto", ...from(what, "goto") })) pending = { name: what, data }; }
    /** Puts a new clip into this one and gives it back. It has started by then. */
    add(clip, options = {}) { return addTo(this, clip, options); }
    remove() { removeFrom(this.#me); }
    /** Begins a sound of audio/ or music/ at the end of this step and gives it back. One that goes round ends with the clip. */
    sound(name, options = {}) {
      const m = this.#me, { pan = 0, ...how } = soundOptions("sound", options, ["volume", "pan", "speed", "loop"]);
      if (pan !== "place") soundNumber("pan", pan);
      let place;
      if (pan === "place") { const { way: [a, , c, , e], middle: [x, y] } = wayOf(m); place = a * x + c * y + e; }
      return newSound("sound", name, { ...how, ...(pan === "place" ? { place } : { pan }), clip: m.last ? undefined : m.id }, m.owner);
    }
    /** Gives a function that ends it. */
    on(event, fn) { return listen(this, event, fn); }
    tell(event, ...args) {
      if (typeof event !== "string" || !event) throw new Error(`tell takes the name of an event, not ${show(event)}.`);
      if (isThere(this)) emit(this, event, args);
    }
    /** Goes to these numbers in so many seconds. Its promise gives whether it got there: another move may take over. */
    to(goal, seconds, options) { return move(this, "to", goal, seconds, options); }
    /** Goes from these numbers to where it is now. */
    from(start, seconds, options) { return move(this, "from", start, seconds, options); }
    wait(seconds) {
      const long = stepsOf("wait", seconds);
      return this.#me.last ? new Promise(() => {}) : begins(waiter(this, { parts: null, over: false, at: 0, wait: 0, long }));
    }
    /** When the part that plays once is over. */
    ended() {
      const m = this.#me;
      if (!m.last && !this.playing) { const w = waiter(this); comes(w); return w.promise; }
      // An end in this step is that of what played before.
      return nextOf(this, "end", m.played === tick ? tick : -1, false);
    }
    /** When an event comes the next time. Its promise gives what the event gives. */
    next(event) {
      if (typeof event !== "string" || !event) throw new Error(`next takes the name of an event, not ${show(event)}.`);
      return nextOf(this, event, -1, true);
    }
    /** Ends its moves where they are, or only that of one number. */
    halt(name) {
      if (name !== undefined && name !== true && typeof name !== "string") throw new Error(`halt takes the name of a number such as "x", not ${show(name)}.`);
      // A walk goes on to the next tile, but with halt(true) it ends here.
      if (typeof name !== "string" && this.#me.walk) act(this.#me, { do: "halt", now: name === true });
      if (name === true) { endWalk(this.#me, false); name = undefined; }
      for (const j of [...(this.#me.moves ?? [])]) if (name === undefined) finish(j, false); else take(j, name);
    }
    /** Goes along a list of cells of the map that it stands on, so many tiles in a second. Its promise gives whether it
     * got there: another walk may take over. */
    walk(map, way, options = {}) {
      const m = this.#me;
      if (!(map instanceof Ground)) throw new Error(`walk takes a map first, such as this.scene.ground, not ${show(map)}.`);
      if (!Array.isArray(way) || !way.every((c) => Array.isArray(c) && c.length === 2 && c.every(isCell))) throw new Error(`walk takes a list of cells, such as [[1, 2], [2, 2]], not ${Array.isArray(way) ? "this one" : show(way)}.`);
      if (typeof options !== "object" || options === null) throw new Error(`walk takes { speed } after the cells, not ${show(options)}.`);
      for (const key of Object.keys(options)) if (key !== "speed") throw new Error(`walk does not take ${key}. It takes speed.`);
      const { speed = 3 } = options;
      if (typeof speed !== "number" || !Number.isFinite(speed) || speed <= 0) throw new Error(`speed takes a number above 0, such as 3 for three tiles in a second, not ${show(speed)}.`);
      if (m.last || mine(map).last) return new Promise(() => {});
      const number = act(m, { do: "walk", map: mine(map).id, way, speed });
      endWalk(m, false);
      m.walk = { number, waits: waiter(this) };
      return m.walk.waits.promise;
    }
    /** Every clip inside, or those of a name or a class. */
    all(what) {
      const m = this.#me, isClass = typeof what === "function";
      if (what !== undefined && typeof what !== "string" && !isClass) throw new Error(`all takes the name of a clip or a class, not ${show(what)}.`);
      const found = (m.last ? [] : ask({ do: "all", id: m.id, clip: isClass ? undefined : what })).map((id) => objectOf(id));
      return isClass ? found.filter((o) => o instanceof what) : found;
    }
    toScene(x, y) {
      two("toScene", x, y);
      const [a, b, c, d, e, f] = wayOf(this.#me).way;
      return { x: a * x + c * y + e, y: b * x + d * y + f };
    }
    /** In a clip that is squeezed to nothing every point is its middle. */
    fromScene(x, y) {
      two("fromScene", x, y);
      const { way: [a, b, c, d, e, f], middle } = wayOf(this.#me), size = a * d - b * c, u = x - e, v = y - f;
      const at = { x: (d * u - c * v) / size, y: (a * v - b * u) / size };
      return Number.isFinite(at.x) && Number.isFinite(at.y) ? at : { x: middle[0], y: middle[1] };
    }
    toFront() { act(this.#me, { do: "restack", front: true }); }
    toBack() { act(this.#me, { do: "restack", front: false }); }
    get part() { const m = this.#me; return m.last ? m.last.part : ask({ do: "part", id: m.id }); }
    get name() { return this.#me.name; }
    get parent() { return this.#me.parent; }
    get scene() { return this.#me.scene ?? this; }
    static {
      mine = (o) => o.#me;
      PROPS.forEach((name, prop) => {
        if (ON_MAP.includes(name)) return;
        const yesNo = YES_NO.includes(name);
        // Only a depth can be none, which is no number.
        const num = name === "depth" ? (m) => { const v = m.last ? m.last.nums[prop] : host.num(m.id, prop); return Number.isNaN(v) ? null : v; }
          : (m) => (m.last ? m.last.nums[prop] : host.num(m.id, prop));
        Object.defineProperty(this.prototype, name, {
          get: yesNo ? function () { return num(this.#me) !== 0; } : function () { return num(this.#me); },
          set(value) { set(this.#me, name, prop, value); },
        });
      });
    }
  }
  class Scene extends Clip {
    /** What goto gave it. */
    get data() { return mine(this).data; }
    /** The same scene with the same data, from its beginning. */
    restart() {
      const m = mine(this);
      if (m.last) return;
      act(m, { do: "restart" });
      pending = { name: game.scene, data: m.data };
    }
  }

  // Maps. Which tile is where, and how one walks, is in src/maps.rs.

  /** A whole number that a cell can have. The lists of cells go to Rust as they are. */
  const isCell = (n) => Number.isInteger(n) && Math.abs(n) < 2 ** 31;
  /** The place of a walk is empty again, and who waited for it goes on. */
  function endWalk(m, value) {
    const w = m.walk;
    m.walk = null;
    if (w) comes(w.waits, value);
  }
  /** A column and a row. Any numbers will do: outside of the map there is nothing. */
  function cellFor(call, col, row, high = 0) {
    for (const n of [col, row]) if (typeof n !== "number" || !Number.isFinite(n)) throw new Error(`${call} takes a column and a row, such as 3, 2, not ${show(n)}.`);
    if (typeof high !== "number" || !Number.isFinite(high)) throw new Error(`high takes a number of steps, not ${show(high)}.`);
  }
  /** The same as a list, such as [3, 2]. */
  function placeOf(call, at) {
    if (!Array.isArray(at) || at.length !== 2 || !at.every(Number.isFinite)) throw new Error(`${call} takes cells such as [3, 2], not ${Array.isArray(at) ? `[${at.map(show).join(", ")}]` : show(at)}.`);
    return at;
  }
  function placesOf(call, name, all) {
    if (!Array.isArray(all)) throw new Error(`${name} takes a list of cells, such as [[1, 2], [2, 2]], not ${show(all)}.`);
    return all.map((at) => placeOf(call, at));
  }
  function optionsOf(call, options, all) {
    if (typeof options !== "object" || options === null) throw new Error(`${call} takes { ${all.join(", ")} } at the end, not ${show(options)}.`);
    for (const key of Object.keys(options)) if (!all.includes(key)) throw new Error(`${call} does not take ${key}. It takes ${all.join(", ")}.`);
    return options;
  }
  function yesNo(name, value) { if (typeof value !== "boolean") throw new Error(`${name} takes true or false, not ${show(value)}.`); return value; }

  /** What the game's own rule was just asked, with what the usual one says. The engine may stop a rule without a word, so
   * each step begins without one. */
  let asking = null;
  const usual = (o, kind, at) => (asking?.map === mine(o) && asking.kind === kind && asking.at.every((n, i) => n === at[i]) ? asking.usual : undefined);
  /** Asks a map something that a rule of the game may decide. `read` makes a number of what that gives. */
  function searched(o, what, none, kind, own, read) {
    const map = mine(o), before = asking;
    if (map.last) return none;
    const rule = own && ((a, b, c, d, usual) => {
      asking = { map, kind, at: kind === "step" ? [a, b, c, d] : [a, b, c], usual };
      return read(kind === "step" ? own([a, b], [c, d]) : own(a, b, c));
    });
    try {
      const answer = JSON.parse(host.search(JSON.stringify({ id: map.id, ...what }), rule ?? null));
      if (answer.error !== undefined) throw new Error(answer.error);
      return answer.ok ?? none;
    } finally { asking = before; }
  }
  /** What path and reach have in common. */
  function wayOptions({ corners = false, avoid = [], rule }, call) {
    if (rule !== undefined && typeof rule !== "function") throw new Error(`rule takes a function such as (to, from) => 1, not ${show(rule)}.`);
    return [{ corners: yesNo("corners", corners), avoid: placesOf(call, "avoid", avoid) }, rule];
  }
  function costOf(answer) {
    if (answer === false) return -1;
    if (typeof answer !== "number" || !(answer >= 0)) throw new Error("The rule for steps must give a number or false.");
    return answer;
  }
  function hiddenOf(answer) {
    if (typeof answer !== "boolean") throw new Error("The rule for sight must give true or false.");
    return Number(answer);
  }

  /** What could be reached when the map was asked. It is worked out and kept in Rust. */
  class Area {
    #number; #cells;
    constructor(number) { this.#number = number; Object.freeze(this); }
    /** Without a number the map was gone. */
    #ask(what, none) { return this.#number === null ? none : ask({ do: "map", id: 0, area: this.#number, ...what }); }
    /** All cells but the start, row by row. */
    get cells() { return (this.#cells ??= freeze(this.#ask({ ask: "area_cells" }, []))); }
    has(col, row) { cellFor("has", col, row); return this.#ask({ ask: "area_cost", col, row }, null) !== null; }
    cost(col, row) { cellFor("cost", col, row); return this.#ask({ ask: "area_cost", col, row }, null); }
    way(col, row) { cellFor("way", col, row); return this.#ask({ ask: "area_way", col, row }, null); }
  }
  const word = (call, what, value) => { if (typeof value !== "string" || !value) throw new Error(`${call} takes ${what}, not ${show(value)}.`); return value; };

  /** An instance that shows a map. What stands on the map is inside it. */
  class Ground extends Clip {
    get cols() { return mine(this).map.cols; }
    get rows() { return mine(this).map.rows; }
    /** The name in the map's file, and the map's own values. */
    get name() { return mine(this).map.name; }
    get data() { return mine(this).map.data; }
    /** The name of a tile: on a layer, or else the top one. */
    tile(col, row, layer) {
      cellFor("tile", col, row);
      return asked(this, { ask: "tile", col, row, layer: layer === undefined ? undefined : word("tile", "the id of a layer after the cell", layer) }, null);
    }
    /** The row of that tile in the tile set. */
    about(col, row, layer) {
      const tile = this.tile(col, row, layer), known = mine(this).tiles;
      if (tile === null) return null;
      if (!known.has(tile)) known.set(tile, freeze(asked(this, { ask: "row", tile }, null)));
      return known.get(tile);
    }
    /** Whether a column of the top tile says yes. */
    is(column, col, row) {
      word("is", 'the name of a column of the tile set, such as "walk"', column);
      cellFor("is", col, row);
      return asked(this, { ask: "is", column, col, row }, false);
    }
    height(col, row) { cellFor("height", col, row); return asked(this, { ask: "height", col, row }, null); }
    /** All cells that a tile is on. */
    find(tile) { return asked(this, { ask: "find", tile: word("find", "the name of a tile", tile) }, []); }
    /** The clips that the map's objects made, or those of one clip. */
    objects(clip) { return asked(this, { ask: "objects", clip: clip === undefined ? undefined : word("objects", "the name of a clip", clip) }, []).map((id) => objectOf(id)); }
    /** The one with this name or id. */
    object(name) {
      const id = asked(this, { ask: "object", name: word("object", "the name or the id of an object", name) }, null);
      return id === null ? null : objectOf(id);
    }
    /** The objects without a clip: starts, goals, traps. */
    places(kind) {
      const all = mine(this).map.places;
      return kind === undefined ? all : all.filter((p) => p.kind === word("places", "a kind of place", kind));
    }
    /** All the objects whose name or id is this one, in the order of the file. */
    named(name) { return asked(this, { ask: "named", name: word("named", "the name or the id of an object", name) }, []); }
    /** All the objects of this kind, areas and clips alike, in the order of the file. */
    of_kind(kind) { return asked(this, { ask: "of_kind", kind: word("of_kind", "a kind of object", kind) }, []); }
    /** All the objects and areas over a cell, in the order of the file. */
    at(col, row) { cellFor("at", col, row); return asked(this, { ask: "at", col, row }, []); }
    /** Where a cell is in the scene: on the ground there, or so many steps high. */
    toScene(col, row, high) { cellFor("toScene", col, row, high); return asked(this, { ask: "to_scene", col, row, high }, null); }
    /** The tile that one sees at a point of the scene. */
    toTile(x, y) { two("toTile", x, y); return asked(this, { ask: "to_tile", x, y }, null); }
    /** The same with fractions, on the ground. */
    toPlace(x, y) { two("toPlace", x, y); return asked(this, { ask: "to_place", x, y }, null); }
    /** The cheapest way from one cell to another, without the start, or null. */
    path(from, to, options = {}) {
      const { near = false, most, ...rest } = optionsOf("path", options, ["corners", "near", "most", "avoid", "rule"]);
      if (most !== undefined && !(Number.isSafeInteger(most) && most > 0)) throw new Error(`most takes a whole number of cells from 1, not ${show(most)}.`);
      const [how, rule] = wayOptions(rest, "path");
      return searched(this, { ask: "path", from: placeOf("path", from), to: placeOf("path", to), near: yesNo("near", near), most, ...how }, null, "step", rule, costOf);
    }
    /** What can be reached from a cell when all steps together cost at most so much. */
    reach(from, options = {}) {
      const { steps, ...rest } = optionsOf("reach", options, ["steps", "corners", "avoid", "rule"]);
      if (typeof steps !== "number" || !(steps >= 0)) throw new Error(`reach needs steps, the most that a way may cost: reach([2, 3], { steps: 5 }), not ${show(steps)}.`);
      const [how, rule] = wayOptions(rest, "reach");
      // In JSON there is no number without end.
      return new Area(searched(this, { ask: "reach", from: placeOf("reach", from), steps: steps === Infinity ? null : steps, ...how }, null, "step", rule, costOf));
    }
    /** What a step to a cell beside costs by the tile set, or false. */
    step(to, from) {
      const known = usual(this, "step", [...placeOf("step", to), ...placeOf("step", from)]);
      return known === undefined ? asked(this, { ask: "step", to, from }, false) : known >= 0 && known;
    }
    /** Whether one sees from one cell to another. */
    sees(from, to, options = {}) {
      const { blocks } = optionsOf("sees", options, ["blocks"]);
      if (blocks !== undefined && typeof blocks !== "function") throw new Error(`blocks takes a function such as (col, row, line) => m.height(col, row) > line, not ${show(blocks)}.`);
      return searched(this, { ask: "sees", from: placeOf("sees", from), to: placeOf("sees", to) }, false, "sight", blocks, hiddenOf);
    }
    /** Whether a cell hides by the tile set what is behind it from a line that is so high there. */
    hides(col, row, line) {
      cellFor("hides", col, row);
      if (!Number.isFinite(line)) throw new Error(`hides takes how high the line is after the cell, not ${show(line)}.`);
      const known = usual(this, "sight", [col, row, line]);
      return known === undefined ? asked(this, { ask: "hides", col, row, line }, false) : known === 1;
    }
    /** Colours cells under a name until they are taken away: mark(name, null), or mark(null) for all. */
    mark(name, cells, options = {}) {
      if (name === null) { asked(this, { ask: "mark" }, null); return; }
      word("mark", 'a name such as "walk", or null for all', name);
      const { color, alpha } = optionsOf("mark", options, ["color", "alpha"]);
      if (color !== undefined) word("color", 'one such as "#3b82f6"', color);
      if (alpha !== undefined) fits("alpha", alpha);
      asked(this, { ask: "mark", name, cells: cells === null ? null : placesOf("mark", "mark", cells), color, alpha }, null);
    }
    /** Puts a new clip on the map: { col, row }, and what add takes elsewhere. */
    add(clip, options = {}) {
      if (typeof options !== "object" || options === null) throw new Error(`add takes { col, row } after the name, not ${show(options)}.`);
      const { col, row, high = 0, ...rest } = options;
      for (const key of ["x", "y", "depth"]) if (key in rest) throw new Error(`On a map a clip has a column and a row and no ${key}: add(${show(clip)}, { col, row }).`);
      cellFor("add", col, row, high);
      return addTo(this, clip, rest, [col, row, high]);
    }
    /** Puts a clip of the scene on the map. */
    stand(clip, col, row) {
      const m = clipOf("stand", clip);
      cellFor("stand", col, row);
      if (m.last || mine(this).last) return;
      act(m, { do: "stand", map: mine(this).id, col, row });
      endWalk(m, false);
      for (const j of [...(m.moves ?? [])]) for (const name of ["x", "y"]) take(j, name);
      m.parent = this;
      stands(clip);
    }
    /** Takes a clip off the map. It stays where it is in the scene. */
    leave(clip) {
      const m = clipOf("leave", clip);
      if (m.last || mine(this).last) return;
      m.parent = objectOf(act(m, { do: "leave", map: mine(this).id }));
      endWalk(m, false);
      for (const [name, how] of standing) if (Object.getOwnPropertyDescriptor(clip, name)?.get === how.get) delete clip[name];
    }
  }
  /** Asks a map. One that is gone answers with what there is outside. */
  function asked(o, what, none) { const m = mine(o); return m.last ? none : ask({ do: "map", id: m.id, ...what }) ?? none; }
  function clipOf(call, clip) {
    if (!(clip instanceof Clip)) throw new Error(`${call} takes a clip first, such as this.hero, not ${show(clip)}.`);
    return mine(clip);
  }
  /** Gives a clip that was put on a map its column, row and the others. */
  function stands(o) {
    const m = mine(o);
    for (const [name, how] of standing) {
      const own = Object.getOwnPropertyDescriptor(o, name);
      if (own && "value" in own) {
        delete o[name];
        if (own.value !== undefined) tell(`${m.owner} sets ${name} as a field, but each clip on a map has that already. Choose another name.`, m.owner);
      }
      give(o, name, how);
    }
  }
  /** What the news tells of a walk. */
  function stroll({ kind, what }) {
    const o = objects.get(what.id);
    if (!isThere(o)) return;
    const m = mine(o);
    if (kind === "step") { emit(o, "step", [what.col, what.row]); return; }
    // Another one has begun meanwhile.
    if (m.walk?.number !== what.number) return;
    endWalk(m, kind === "arrive");
    if (kind === "arrive") emit(o, "arrive", []);
  }

  // Sounds. Which file is meant, how many there are at once and when one is over is in src/sounds.rs.

  /** What the library knows of a sound. */
  let ofSound;
  const meOf = (o) => (o instanceof Sound ? ofSound(o) : mine(o));
  function soundNumber(name, value) {
    if (typeof value !== "number" || !Number.isFinite(value)) throw new Error(`${name} takes a number, not ${show(value)}.`);
    return value;
  }
  const loud = (name, value) => Math.min(4, Math.max(0, soundNumber(name, value)));
  function fadeOf(call, fade) {
    if (typeof fade !== "number" || !Number.isFinite(fade) || fade < 0) throw new Error(`${call} takes seconds, such as 0.5, not ${show(fade)}.`);
    return fade;
  }
  function soundOptions(call, options, all) {
    if (typeof options !== "object" || options === null) throw new Error(`${call} takes { ${all.join(", ")} } after the name, not ${show(options)}.`);
    for (const key of Object.keys(options)) if (!all.includes(key)) throw new Error(`${call} does not take ${key}. It takes ${all.join(", ")}.`);
    const { volume = 1, speed = 1, loop = false } = options;
    if (soundNumber("speed", speed) <= 0) throw new Error(`speed takes a number above 0, such as 1.2, not ${speed}.`);
    if (typeof loop !== "boolean") throw new Error(`loop takes true or false, not ${show(loop)}.`);
    return { ...options, volume: loud("volume", volume), speed, loop };
  }
  function newSound(call, name, how, owner) {
    if (typeof name !== "string" || !name) throw new Error(`${call} takes the name of a sound in audio/ or music/, not ${show(name)}.`);
    const number = ask({ do: call, name, ...how, seed: vary() });
    // The rest is what a move wants to know of what it moves.
    return new Sound({ number, volume: how.volume, owner, id: -1, last: null, away: false, moves: null, late: 0, lateAt: -1 });
  }
  class Sound {
    #me;
    constructor(m) { this.#me = m; }
    static { ofSound = (o) => o.#me; }
    get volume() { return this.#me.volume; }
    set volume(value) {
      const m = this.#me;
      m.volume = loud("volume", value);
      ask({ do: "sound_volume", number: m.number, volume: m.volume });
    }
    /** Until it is over or told to stop. */
    get playing() { return ask({ do: "sound_plays", number: this.#me.number }); }
    /** Ends it, in so many seconds. */
    stop(fade = 0) { ask({ do: "end_sound", number: this.#me.number, fade: fadeOf("stop", fade) }); }
    /** Goes to another volume in so many seconds, as a clip goes to a place. */
    to(goal, seconds, options) {
      for (const key of Object.keys(goal ?? {})) if (key !== "volume") throw new Error(`to cannot move ${key} of a sound. It moves volume.`);
      return move(this, "to", goal, seconds, options);
    }
  }
  const volumes = { all: 1, music: 1 };
  function turnAll(which, name, value) { volumes[which] = loud(name, value); ask({ do: "volumes", ...volumes }); }
  const sounds = Object.freeze({
    /** Plays one piece at a time, also when another scene opens. null ends it. "fade" is for the one that plays now. */
    music(name, options = {}) {
      const { fade = 0, ...how } = soundOptions("music", options, ["fade", "volume", "speed", "loop"]);
      fadeOf("fade", fade);
      if (name === null) { ask({ do: "music", fade }); return null; }
      return newSound("music", name, { ...how, fade }, now?.m.owner ?? "");
    },
    /** How loud everything is. */
    get volume() { return volumes.all; },
    set volume(value) { turnAll("all", "volume", value); },
    /** How loud the music is besides. */
    get musicVolume() { return volumes.music; },
    set musicVolume(value) { turnAll("music", "musicVolume", value); },
    /** Ends all sounds, and the music. */
    stop() { ask({ do: "end_sounds" }); },
  });
  /** A frame or a button asks for one. */
  function noise({ name, volume }) {
    try { newSound("sound", name, { volume, speed: 1, loop: false }, ""); } catch (e) { tell(e.message, ""); }
  }

  /** What the scene that opens next is given, and what the one that is open was given. */
  let pending = null, data = host.data;
  /** Whether the game is paused, and whether it was when this step began. */
  let paused = false, still = false;
  let steps = 0;
  function pause(on) { paused = on; ask({ do: "pause", on }); }
  const game = Object.freeze({
    get scene() { return ask({ do: "scene" }); },
    /** Seconds played. Paused ones do not count. */
    get time() { return steps / rate; },
    get steps() { return steps; },
    get paused() { return paused; },
    pause() { pause(true); },
    resume() { pause(false); },
    say(...what) { console.log(...what); },
  });

  // Keys and the pointer, as they are in this step. Only takeIn() changes them, before anything else of a step runs.

  const KEYS = new Set(ask({ do: "keys" }));
  const held = new Set();
  let hits = new Set(), ups = new Set(), typed = "", wheel = 0;
  const pressed = (call, all) => (name) => {
    if (typeof name !== "string") throw new Error(`keys.${call} takes the name of a key such as "left", not ${show(name)}.`);
    if (!KEYS.has(name)) ask({ do: "no_key", name });
    return all().has(name);
  };
  const keys = Object.freeze({
    down: pressed("down", () => held),
    /** Went down in this step, also when it is up again by now. */
    hit: pressed("hit", () => hits),
    up: pressed("up", () => ups),
    get typed() { return typed; },
  });

  /** The mouse, which is number 0, and the fingers on the glass, in the order in which they came down. One that was
   * lifted is still here for that step. */
  const hands = new Map();
  /** What `pointer` tells: the mouse, or the first finger. "on" is the number of a clip, and "clip" its object once known. */
  const lead = { id: 0, x: 0, y: 0, down: false, hit: false, up: false, here: false, on: null, clip: null };
  const pointer = Object.freeze({
    get x() { return lead.x; },
    get y() { return lead.y; },
    get down() { return lead.down; },
    get hit() { return lead.hit; },
    get up() { return lead.up; },
    /** Whether it is over the game. */
    get here() { return lead.here; },
    /** The clip that it went down on, until the step in which it was let go is over. */
    get on() {
      if (lead.on !== null) lead.clip ??= objectOf(lead.on) ?? null;
      return lead.clip;
    },
    /** Turned in this step, in notches. Down is above 0. */
    get wheel() { return wheel; },
    /** The mouse while it is over the game or down, and every finger. */
    get all() { return [...hands.values()].filter((h) => h.here || h.down || h.up).map(({ id, x, y, down, hit, up }) => ({ id, x, y, down, hit, up })); },
  });

  /** Takes in what came since the last step. */
  function takeIn(input) {
    // A key that did both went down first.
    for (const k of input.down) held.add(k);
    for (const k of input.up) held.delete(k);
    [hits, ups, typed, wheel] = [new Set(input.down), new Set(input.up), input.typed, input.wheel];
    for (const h of hands.values()) if (h.touch && !h.down) hands.delete(h.id); else h.hit = h.up = false;
    if (!lead.down) lead.on = lead.clip = null;
    lead.hit = lead.up = false;
    for (const f of input.fingers) point(f);
  }

  function point(f) {
    const was = hands.get(f.id), began = f.down && !was?.down, ended = !f.down && !!was?.down;
    // Where it was let go outside, or left, says nothing.
    const at = f.down || f.here || !was ? f : was;
    const h = { id: f.id, x: at.x, y: at.y, down: f.down, hit: began || !!was?.hit, up: ended || !!was?.up, here: f.touch ? f.down : f.here, touch: f.touch };
    // One that comes down again comes after the others.
    if (began && f.touch) hands.delete(f.id);
    hands.set(f.id, h);
    // Nobody takes over from one that is down. A mouse that only lies there does not take over at all.
    if (lead.id !== f.id && !lead.down && (began || (!f.touch && (was ? was.x !== h.x || was.y !== h.y || was.here !== h.here : h.here)))) lead.id = f.id;
    if (lead.id !== f.id) return;
    [lead.x, lead.y, lead.down, lead.here] = [h.x, h.y, h.down, h.here];
    lead.hit ||= began;
    lead.up ||= ended;
    if (began) [lead.on, lead.clip] = [f.on, f.on === null ? null : objects.get(f.on) ?? null];
  }

  /** The object of an instance on the stage. One that came in the middle of a step is made when it is first asked for. */
  const objectOf = (id) => objects.get(id) ?? make(id);

  /** The file with the class of a clip or scene. */
  const codes = new Map();
  function codeOf(file) {
    if (!codes.has(file)) codes.set(file, file.replace(/\.(clip|scene)\.(yaml|json)$/i, ".ts"));
    return codes.get(file);
  }

  function make(id) {
    const info = ask({ do: "about", id });
    if (!info) return undefined;
    const owner = codeOf(info.file);
    const parent = info.holder === null ? null : objectOf(info.holder);
    // Its holder's own code may just have asked for it.
    if (objects.has(id)) return objects.get(id);
    const given = [...(info.stands ? standing : []), ...Object.keys(info.settings).map((n) => [n, setting(n)]), ...info.names.map((n) => [n, instance(n)])];
    const m = {
      id, owner, file: info.file, name: info.name, parent, scene: id === 0 ? null : objectOf(0), started: false, away: false, last: null,
      data: id === 0 ? data : undefined, heard: null, given: new Set(), attends: false,
      moves: null, played: -1, late: 0, lateAt: -1, walk: null,
      // Of a map: what stays the same, and the rows of its tiles. Of what a map's object made: the object's data.
      map: info.map ? freeze(ask({ do: "map", id, ask: "about" })) : null, tiles: info.map ? new Map() : null, object: info.data ?? null,
      stamp: -1, child: null, value: null, give: (o) => { for (const [name, how] of given) give(o, name, how); },
    };
    const Base = id === 0 ? Scene : info.map ? Ground : Clip;
    let Class = host.classOf(info.file) ?? Base;
    if (Class !== Base && !(Class.prototype instanceof Base)) {
      tell(`${owner} needs: export default class ${Class.name || "Name"} extends ${Base.name}`, owner);
      Class = Base;
    }
    if (cut.has(Class)) Class = Base;
    const before = now;
    now = { m, name: "", fn: Class };
    try { making = m; new Class(); } catch (e) { fail(e, m); }
    now = before;
    // Its own constructor did not get as far as Clip's.
    if (!objects.has(id)) { making = m; new Base(); }
    making = null;
    const o = objects.get(id);
    look(o, m, given);
    if (parent && info.name) give(parent, info.name, instance(info.name));
    attend(o);
    return o;
  }

  /** Puts back what the fields of its class have hidden, and tells of it. */
  function look(o, m, given) {
    for (const name of Object.getOwnPropertyNames(o)) {
      const field = Object.getOwnPropertyDescriptor(o, name), was = given.find((g) => g[0] === name);
      if (ours.has(field.get) || !(was || has(Clip.prototype, name) || (m.id === 0 && has(Scene.prototype, name)))) continue;
      delete o[name];
      if (was) give(o, ...was);
      // One without a value only says its type.
      if (field.value !== undefined) tell(`${m.owner} sets ${name} as a field. Set this.${name} in start() instead.`, m.owner);
    }
  }

  // Calls into the game's code.

  /** The call that runs. When a step begins and it is still there, the engine has stopped it. */
  let now = null;
  /** What was stopped in this step. It is not called again in it, or every clip of a kind would use up the time. */
  const cut = new Set();

  function tell(text, where, key = text) {
    if (told.has(key)) return;
    told.add(key);
    host.say("error", text, where);
  }
  function fail(error, m) {
    const text = error instanceof Error ? error.message || error.name : String(error), at = place(error?.stack);
    tell(text, at ? error.stack : m?.owner ?? "", at || text);
  }

  /** Calls a method if the object has it. A mistake in it ends this call and nothing else. */
  function run(o, name, args) { call(mine(o), name, o[name], o, args); }
  /** Calls a function for a clip, which is the one that a mistake in it is told of. */
  function call(m, name, fn, self, args) {
    if (typeof fn !== "function" || cut.has(fn)) return;
    const before = now;
    try {
      now = { m, name, fn };
      const answer = fn.apply(self, args);
      if (answer instanceof Promise) answer.then(undefined, (e) => fail(e, m));
    } catch (e) { fail(e, m); }
    now = before;
  }
  const isIn = (m) => !m.last && !m.away;
  const isThere = (o) => o && isIn(mine(o));

  // A step: these lists one after the other. A call that the engine stops ends step() as well, and the next step() goes
  // on behind it.
  const buttons = [], gone = [], fresh = [], late = [], calls = [], noises = [], ends = [], walks = [], all = [], leaving = [], once = [0];
  let list = 0, at = 0;
  /** Not all clips are in "all", but those in a menu, or without some that have no object yet. */
  let some = false;
  const plan = [
    [buttons, (b) => { const o = objects.get(b.id); if (o && mine(o).started) button(b); else late.push(b); }],
    [gone, (id) => { const o = objects.get(id); if (o) { settle(o); farewell(o); } }],
    [fresh, objectOf],
    [fresh, start],
    // The mouse was already where they appeared.
    [late, button],
    [calls, answer],
    [noises, noise],
    [ends, ({ id, label }) => { const o = objects.get(id); if (isThere(o)) emit(o, "end", [label ?? undefined]); }],
    [walks, stroll],
    // What is added from here on is updated in the next step.
    [once, gather],
    [once, sweep],
    [moves, advance],
    [all, (o) => { const m = mine(o); if (m.started && !m.last && !m.away) call(m, "update", o.update, o, [dt]); }],
    [once, turn],
    [leaving, farewell],
    [once, () => { open = true; bring(); }],
  ];
  const rate = ask({ do: "rate" }), dt = 1 / rate;

  /** Its start(), once. */
  function start(id) {
    const o = objects.get(id);
    if (!isThere(o) || mine(o).started) return;
    mine(o).started = true;
    run(o, "start", id === 0 ? [mine(o).data] : mine(o).object ? [mine(o).object] : []);
  }

  function button({ id, kind, point }) { const o = objects.get(id); if (isThere(o) && mine(o).started) emit(o, kind, point ? [{ x: point[0], y: point[1] }] : []); }

  function gather() {
    const ids = still ? ask({ do: "menu" }) : ask({ do: "order", again: some });
    some = still;
    if (!ids) return;
    all.length = 0;
    for (const id of ids) { const o = objects.get(id); if (o) all.push(o); else some = true; }
  }

  /** The end of a step, where another scene may open. */
  function turn() {
    const turned = ask({ do: "turn" });
    if (!turned) return;
    const { to, skipped, was, went } = turned, next = pending;
    pending = null;
    if (skipped.length) host.say("warn", `Several scenes were asked for in one step: ${[...skipped, to].join(", ")}. The last one counts.`, "");
    if (!was) return;
    data = next?.name === to ? next.data : undefined;
    paused = false;
    moves.length = due.length = had = 0;
    // Another scene has the number 0 too, so how this one was has to be known before.
    const scene = objects.get(0);
    if (scene) mine(scene).last = was;
    // Those that the timeline took away in this step come first.
    for (const id of new Set([...[...objects.values()].filter((o) => mine(o).away).map((o) => mine(o).id), ...went])) if (objects.has(id)) leaving.push(objects.get(id));
    leaving.forEach(settle);
  }

  function answer({ id, name }) {
    const o = objects.get(id);
    if (!isThere(o)) return;
    if (typeof o[name] === "function") return run(o, name, []);
    const { file } = mine(o);
    tell(`${whoIs(mine(o))} has no method ${name}. ${ask({ do: "caller", id, name })} calls it.`, file);
  }

  function begin() {
    tick++;
    open = false;
    asking = null;
    still = paused;
    if (!still) steps++;
    const { news, points, input } = JSON.parse(host.step());
    takeIn(input);
    for (const l of [buttons, gone, fresh, late, calls, noises, ends, walks, leaving]) l.length = 0;
    const come = new Set();
    for (const one of news) {
      const kind = Object.keys(one)[0], what = one[kind];
      if (kind === "new") come.add(what.id);
      else if (kind === "gone") { come.delete(what); gone.push(what); }
      else if (kind === "call") calls.push(what);
      else if (kind === "sound") noises.push(what);
      else if (kind === "end") ends.push(what);
      else if (kind === "step" || kind === "arrive" || kind === "halted") walks.push({ kind, what });
      else if (POINTER.includes(kind)) buttons.push({ kind, id: what, point: kind === "press" || kind === "release" ? points.shift() : null });
    }
    fresh.push(...come);
    cut.clear();
    stamp++;
    list = at = 0;
  }

  /**
   * One step of the game, in the order of docs/design/game-code.md. What waits for a promise belongs to the step and runs
   * right after it, in every engine at the same moment, or the same input would not give the same game. QuickJS runs all
   * waiting jobs after each step (src/quick.rs). A browser runs them only when no code is on the stack: whoever does
   * several steps for one picture must not call step() in a plain loop, but go on through a message of a MessageChannel
   * after each one. The picture is drawn after the last of these jobs. A single step needs nothing.
   */
  function step() {
    if (now) {
      cut.add(now.fn);
      const { m, name } = now, key = `${m.owner} ${name}`;
      now = making = asking = null;
      if (!told.has(key)) { told.add(key); host.say("late", name, m.owner); }
    } else begin();
    for (; list < plan.length; list++, at = 0) {
      const [items, work] = plan[list];
      while (at < items.length) { host.begin(); work(items[at++]); }
    }
  }

  /** Gives the objects the classes that classOf has now. Their values stay. */
  function reload() {
    for (const o of objects.values()) {
      const Base = mine(o).id === 0 ? Scene : o instanceof Ground ? Ground : Clip, Class = host.classOf(mine(o).file) ?? Base;
      if (Class === Base || Class.prototype instanceof Base) Object.setPrototypeOf(o, Class.prototype);
      attend(o);
    }
  }

  /**
   * Follows names from the scene on, for somebody outside who asks between two steps, such as a play script. Takes a list
   * in JSON and gives JSON: { value }, or { error }, with { missing, names } when there is no such name but others.
   */
  function seek(path) {
    stamp++;
    const answer = (what) => JSON.stringify(what);
    let at = objectOf(0), way = "";
    const who = () => (at instanceof Clip ? whoIs(mine(at)) : way);
    for (const name of JSON.parse(path)) {
      if (at === null || at === undefined || typeof at !== "object") return answer({ error: `${way} is ${typeof at === "function" ? "a method" : show(at)}, so it has no ${name}.` });
      const isClip = at instanceof Clip;
      if (!(isClip ? name in at : has(at, name))) return answer({ error: `${who()} has no ${name}.`, missing: name, names: namesOf(at, isClip) });
      const next = at[name];
      if (next === undefined && isClip && Object.getOwnPropertyDescriptor(at, name)?.get === instances.get(name)?.get && instances.has(name)) return answer({ error: `There is no ${name} on the stage now.` });
      at = next;
      way = way ? `${way}.${name}` : name;
    }
    if (typeof at === "function") return answer({ error: `${way} is a method and has no value.` });
    if (at instanceof Clip) return answer({ error: `${way} is a clip. Ask for something of it, such as ${way}.x.` });
    if (typeof at === "object" && at !== null) return answer({ error: `${way} is ${Array.isArray(at) ? "a list" : "an object"}. Ask for something in it.` });
    if (typeof at === "number" && !Number.isFinite(at)) return answer({ error: `${way} is ${at}, which is no number to compare.` });
    return answer({ value: ["number", "string", "boolean"].includes(typeof at) ? at : null });
  }
  /** What can be asked of something, without its methods. */
  function namesOf(o, isClip) {
    const names = new Set(Object.getOwnPropertyNames(o));
    if (isClip) for (let p = Object.getPrototypeOf(o); p && p !== Object.prototype; p = Object.getPrototypeOf(p)) {
      for (const [name, how] of Object.entries(Object.getOwnPropertyDescriptors(p))) if (how.get) names.add(name);
    }
    return [...names];
  }

  // Chance. All of it comes from one row of numbers, so the same seed gives the same game.

  let seed = 0, draw = null;
  /** A second row, for how sounds vary, so that a sound more or less changes nothing else in the game. */
  let vary = null;
  function sow(value) {
    if (typeof value !== "number" || value >>> 0 !== value) throw new Error(`seed takes a whole number from 0 to 4294967295, not ${show(value)}.`);
    seed = value;
    draw = chance(value);
    vary = chance(value ^ 0x736f756e);
  }
  sow(host.seed ?? Date.now() >>> 0);
  const listed = (call, list) => { if (!Array.isArray(list)) throw new Error(`random.${call} takes a list, not ${show(list)}.`); };
  /** From 0 up to 1, but never 1. */
  const random = () => draw() / 4294967296;
  const below = (n) => Math.floor(random() * n);
  Object.assign(random, {
    /** A whole number from one to the other. Both can come. */
    whole(from, to) {
      for (const n of [from, to]) if (!Number.isSafeInteger(n)) throw new Error(`random.whole takes two whole numbers, such as 1 and 6, not ${show(n)}.`);
      if (from > to) throw new Error(`random.whole takes the smaller number first: random.whole(${to}, ${from}).`);
      return from + below(to - from + 1);
    },
    /** One of a list, or undefined when it is empty. */
    pick(list) { listed("pick", list); return list[below(list.length)]; },
    /** True so often: 0.3 is three times out of ten. */
    chance(part) {
      if (typeof part !== "number" || Number.isNaN(part)) throw new Error(`random.chance takes a number from 0 to 1, not ${show(part)}.`);
      return random() < part;
    },
    /** A new list with the same things in another order. */
    mix(list) {
      listed("mix", list);
      const out = [...list];
      for (let i = out.length - 1; i > 0; i--) { const j = below(i + 1); [out[i], out[j]] = [out[j], out[i]]; }
      return out;
    },
  });
  Object.defineProperty(random, "seed", { get: () => seed, set: sow, enumerable: true });
  Object.freeze(random);
  const gameMath = Object.freeze(Object.defineProperties({}, { ...Object.getOwnPropertyDescriptors(Math), random: { value: random } }));

  // Tables and other data. Each is read when it is first asked for, and stays as it was then.

  const tables = new Map(), datas = new Map();
  function readOnce(all, call, name, make) {
    if (typeof name !== "string" || !name) throw new Error(`${call} takes the name of a file in data/ without its ending, such as "${call === "table" ? "guns" : "story"}", not ${show(name)}.`);
    if (!all.has(name)) all.set(name, make(ask({ do: call, name })));
    return all.get(name);
  }
  const table = (name) => readOnce(tables, "table", name, (found) => {
    if (found.first) host.say("warn", `${found.first} has a formula. Those are not worked out yet.`, new Error().stack);
    return new Table(found);
  });
  const readData = (name) => readOnce(datas, "data", name, (text) => freeze(JSON.parse(text)));

  // What stays for the next time. How much that may be is in src/saves.rs, and where it lies is up to who runs the game.

  /** The most levels of lists and objects in each other. */
  const LEVELS = 100;
  /** Why something cannot be saved. It becomes an error only in set: in one from deep inside, the game's own line would be cut off. */
  class Refused { constructor(says) { this.says = says; } }
  /** A copy of a value with only what JSON can say. `way` is where it is, such as progress.hero, and `around` all that it is in. */
  function asJson(value, way, around) {
    const no = (what, instead) => { throw new Refused(`${way} is ${what}. ${instead}`); };
    if (value instanceof Clip) no("a clip", "Save what you need of it, such as its x and y.");
    if (value instanceof Sound) no("a sound", "Save its name.");
    if (typeof value?.toJSON === "function") value = value.toJSON();
    if (typeof value === "number" && !Number.isFinite(value)) no(value, "Save a number that can be read again, or null.");
    if (["function", "symbol", "bigint"].includes(typeof value)) no(`a ${typeof value}`, "Save text, numbers, true or false, lists and objects.");
    if (typeof value !== "object" || value === null) return value;
    if (value instanceof Map || value instanceof Set) no(`a ${value instanceof Map ? "Map" : "Set"}`, "Save a list of what is in it: [...it].");
    if (around.includes(value)) no("inside itself", "Save each thing once.");
    if (around.length === LEVELS) throw new Refused(`${way.slice(0, 60)}… goes more than ${LEVELS} levels deep. Save something simpler.`);
    const inside = [...around, value];
    if (Array.isArray(value)) return Array.from(value, (v, i) => asJson(v, `${way}[${i}]`, inside));
    // Without a prototype every key is only a key.
    const out = Object.create(null);
    for (const key of Object.keys(value)) out[key] = asJson(value[key], /^[\p{L}_$][\p{L}\p{N}_$]*$/u.test(key) ? `${way}.${key}` : `${way}[${JSON.stringify(key)}]`, inside);
    return out;
  }
  function savedName(call, name) {
    if (typeof name !== "string" || !name) throw new Error(`save.${call} takes a name such as "progress", not ${show(name)}.`);
    return name;
  }
  /** One line in the console, however often it happens. */
  function warn(text) {
    if (told.has(text)) return;
    told.add(text);
    host.say("warn", text, new Error().stack);
  }
  const save = Object.freeze({
    /** Keeps a value for the next time. False when that could not be done. */
    set(name, value) {
      savedName("set", name);
      if (value === undefined) throw new Error(`save.set takes a value after the name. To forget it: save.remove(${show(name)}).`);
      let text;
      try { text = JSON.stringify(asJson(value, name, [])); } catch (e) { throw e instanceof Refused ? new Error(e.says) : e; }
      const why = ask({ do: "keep", name, text });
      if (why !== null) warn(`${name} was not saved. ${why}`);
      return why === null;
    },
    /** A copy of what was kept, or else the second. */
    get(name, other = null) {
      const text = ask({ do: "kept", name: savedName("get", name) });
      if (text === null) return other;
      try { return JSON.parse(text); } catch { warn(`${name} was saved, but cannot be read any more. It counts as not there.`); }
      return other;
    },
    remove(name) {
      const why = ask({ do: "forget", name: savedName("remove", name) });
      if (why !== null) warn(`${name} could not be removed. ${why}`);
    },
    /** All names that there are, sorted. */
    names() { return ask({ do: "kept_names" }); },
  });

  for (const one of [Clip, Scene, Ground, Sound]) { Object.freeze(one.prototype); Object.freeze(one); }
  /** Tells of a promise that failed while nobody caught it. The engine calls it: what is behind an await is in no call. */
  const lost = (error) => fail(error, null);

  return { api: Object.freeze({ Clip, Scene, data: readData, game, gameMath, keys, pointer, random, save, sounds, table }), step, reload, lost, look: seek };
}
