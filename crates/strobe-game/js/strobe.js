// What `import … from "strobe"` gives to a game's code, and the calls into that code. It runs in every engine: all it
// can do comes from `host`, which src/host.rs describes. The places, frames and settings are in Rust. Here are only the
// objects, and in them what the game's own code keeps.

// The numbers of Prop in src/node.rs, in its order.
const PROPS = ["x", "y", "w", "h", "scale", "turn", "alpha", "visible", "depth", "frame", "playing", "off"];
const YES_NO = ["visible", "playing", "off"];
// Setting these changes nothing about what is inside or beside a clip.
const QUIET = ["x", "y", "turn", "alpha"];
// Those that come from the pointer. A clip reacts to it while its code wants one of them.
const POINTER = ["over", "out", "release", "press"];
/** The method for an event: "press" and onPress. */
const method = (event) => `on${event[0].toUpperCase()}${event.slice(1)}`;
// What add takes besides name, pivot and set. The size first: w and h win over scale.
const PLACES = ["scale", "w", "h", "x", "y", "turn", "alpha", "visible", "depth"];

// The first line of the game's own code in an error's stack: "library/Ball.ts:12".
const place = (stack) => {
  const found = /(?:strobe:|(?=(?:library|scenes|logic)\/))([^\n:]+?)(?:\.[tj]s)?:(\d+):\d+/.exec(stack ?? "");
  return found ? `${found[1]}.ts:${found[2]}` : "";
};
const show = (value) => (typeof value === "string" ? JSON.stringify(value) : value === null || typeof value !== "object" ? String(value) : "an object");
const has = Object.hasOwn;

/**
 * `host` has num(id, prop), setNum(id, prop, value), ask(json), step(), say(kind, text, where), classOf(file), and begin(),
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

  function addTo(o, clip, options) {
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
    const ids = act(m, { do: "add", clip, name, pivot, set: Object.fromEntries(Object.entries(set).map(([n, v]) => [n, plain(n, v)])), nums });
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
  const whoIs = (m) => (m.id === 0 ? "The scene" : m.file.replace(/^.*\/|\.clip\.json$/g, ""));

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
    }
    stop() { act(this.#me, { do: "stop" }); }
    /** Goes there and stands still. A scene goes to another scene when it has no such label. */
    goto(what, data) { if (act(this.#me, { do: "goto", ...from(what, "goto") })) pending = { name: what, data }; }
    /** Puts a new clip into this one and gives it back. It has started by then. */
    add(clip, options = {}) { return addTo(this, clip, options); }
    remove() { removeFrom(this.#me); }
    /** Gives a function that ends it. */
    on(event, fn) { return listen(this, event, fn); }
    tell(event, ...args) {
      if (typeof event !== "string" || !event) throw new Error(`tell takes the name of an event, not ${show(event)}.`);
      if (isThere(this)) emit(this, event, args);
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

  /** What the scene that opens next is given, and what the one that is open was given. */
  let pending = null, data;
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

  /** The object of an instance on the stage. One that came in the middle of a step is made when it is first asked for. */
  const objectOf = (id) => objects.get(id) ?? make(id);

  /** The file with the class of a clip or scene. */
  const codes = new Map();
  function codeOf(file) {
    if (!codes.has(file)) codes.set(file, file.replace(/\.(clip|scene)\.json$/, ".ts"));
    return codes.get(file);
  }

  function make(id) {
    const info = ask({ do: "about", id });
    if (!info) return undefined;
    const owner = codeOf(info.file);
    const parent = info.holder === null ? null : objectOf(info.holder);
    // Its holder's own code may just have asked for it.
    if (objects.has(id)) return objects.get(id);
    const given = [...Object.keys(info.settings).map((n) => [n, setting(n)]), ...info.names.map((n) => [n, instance(n)])];
    const m = {
      id, owner, file: info.file, name: info.name, parent, scene: id === 0 ? null : objectOf(0), started: false, away: false, last: null,
      data: id === 0 ? data : undefined, heard: null, given: new Set(), attends: false,
      stamp: -1, child: null, value: null, give: (o) => { for (const [name, how] of given) give(o, name, how); },
    };
    const Base = id === 0 ? Scene : Clip;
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
    tell(text, at ? error.stack : m.owner, at || text);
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
  const isThere = (o) => o && !mine(o).last && !mine(o).away;

  // A step: these lists one after the other. A call that the engine stops ends step() as well, and the next step() goes
  // on behind it.
  const buttons = [], gone = [], fresh = [], late = [], calls = [], ends = [], all = [], leaving = [], once = [0];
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
    [ends, ({ id, label }) => { const o = objects.get(id); if (isThere(o)) emit(o, "end", [label ?? undefined]); }],
    // What is added from here on is updated in the next step.
    [once, gather],
    [all, (o) => { const m = mine(o); if (m.started && !m.last && !m.away) call(m, "update", o.update, o, [dt]); }],
    [once, turn],
    [leaving, farewell],
  ];
  const rate = ask({ do: "rate" }), dt = 1 / rate;

  /** Its start(), once. */
  function start(id) {
    const o = objects.get(id);
    if (!isThere(o) || mine(o).started) return;
    mine(o).started = true;
    run(o, "start", id === 0 ? [mine(o).data] : []);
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
    still = paused;
    if (!still) steps++;
    const { news, points } = JSON.parse(host.step());
    for (const l of [buttons, gone, fresh, late, calls, ends, leaving]) l.length = 0;
    const come = new Set();
    for (const one of news) {
      const kind = Object.keys(one)[0], what = one[kind];
      if (kind === "new") come.add(what.id);
      else if (kind === "gone") { come.delete(what); gone.push(what); }
      else if (kind === "call") calls.push(what);
      else if (kind === "end") ends.push(what);
      else if (POINTER.includes(kind)) buttons.push({ kind, id: what, point: kind === "press" || kind === "release" ? points.shift() : null });
    }
    fresh.push(...come);
    cut.clear();
    stamp++;
    list = at = 0;
  }

  /** One step of the game, in the order of docs/design/game-code.md. Promises that wait run after it, by the engine. */
  function step() {
    if (now) {
      cut.add(now.fn);
      const { m, name } = now, key = `${m.owner} ${name}`;
      now = making = null;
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
      const Base = mine(o).id === 0 ? Scene : Clip, Class = host.classOf(mine(o).file) ?? Base;
      if (Class === Base || Class.prototype instanceof Base) Object.setPrototypeOf(o, Class.prototype);
      attend(o);
    }
  }

  const gameMath = Object.freeze(Object.defineProperties({}, Object.getOwnPropertyDescriptors(Math)));
  for (const one of [Clip, Scene]) { Object.freeze(one.prototype); Object.freeze(one); }
  return { api: Object.freeze({ Clip, Scene, game, gameMath }), step, reload };
}
