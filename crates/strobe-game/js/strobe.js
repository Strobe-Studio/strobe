// What `import … from "strobe"` gives to a game's code, and the calls into that code. It runs in every engine: all it
// can do comes from `host`, which src/host.rs describes. The places, frames and settings are in Rust. Here are only the
// objects, and in them what the game's own code keeps.

// The numbers of Prop in src/node.rs, in its order.
const PROPS = ["x", "y", "w", "h", "scale", "turn", "alpha", "visible", "depth", "frame", "playing", "off"];
const YES_NO = ["visible", "playing", "off"];
// Setting these changes nothing about what is inside or beside a clip.
const QUIET = ["x", "y", "turn", "alpha"];
const EVENTS = { over: "onOver", out: "onOut", release: "onRelease", press: "onPress" };
const METHODS = Object.values(EVENTS);

// The first line of the game's own code in an error's stack: "library/Ball.ts:12".
const place = (stack) => {
  const found = /(?:strobe:|(?=(?:library|scenes|logic)\/))([^\n:]+?)(?:\.[tj]s)?:(\d+):\d+/.exec(stack ?? "");
  return found ? `${found[1]}.ts:${found[2]}` : "";
};
const show = (value) => (typeof value === "string" ? JSON.stringify(value) : value === null || typeof value !== "object" ? String(value) : "an object");
const has = Object.hasOwn;

/**
 * `host` has num(id, prop), setNum(id, prop, value), ask(json), step(), say(kind, text, where), classOf(file), and begin(),
 * which is called right before the game's own code: an engine that stops endless loops counts from there.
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
    if (m.last) return;
    stamp++;
    ask({ ...what, id: m.id });
  }

  /** Answers that stay the same until something changes. */
  function known(m, kind, name) {
    if (m.stamp !== stamp) { m.stamp = stamp; m.child = new Map(); m.value = new Map(); }
    const all = m[kind];
    if (!all.has(name)) all.set(name, ask({ do: kind, id: m.id, name }));
    return all.get(name);
  }

  function set(m, name, prop, value) {
    if (m.last) return;
    if (YES_NO.includes(name)) {
      if (typeof value !== "boolean") throw new Error(`${name} takes true or false, not ${show(value)}.`);
    } else if (typeof value !== "number") throw new Error(`${name} takes a number, not ${show(value)}.`);
    else if (!Number.isFinite(value)) wrongNumber(name, value);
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
  const setting = (name) => shared(settings, name, () => ({
    get() { const m = mine(this); return m.last ? m.last.values[name] : known(m, "value", name); },
    set(value) {
      if (typeof value === "number" && !Number.isFinite(value)) wrongNumber(name, value);
      // No setting takes one of these, and the answer says so.
      if (typeof value === "function" || (typeof value === "object" && value !== null)) value = Array.isArray(value) ? [] : {};
      act(mine(this), { do: "set_value", name, value });
    },
  }));
  /** What the class itself calls so wins, and so do the names of Clip. */
  const give = (o, name, how) => { if (!(name in o)) Object.defineProperty(o, name, how); };

  const from = (what, call) => {
    if (typeof what === "string") return { label: what };
    if (typeof what === "number" && Number.isFinite(what)) return { frame: what };
    throw new Error(`${call} takes a label or a frame, not ${show(what)}.`);
  };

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
    goto(what) { act(this.#me, { do: "goto", ...from(what, "goto") }); }
    get part() { const m = this.#me; return m.last ? m.last.part : ask({ do: "part", id: m.id }); }
    get name() { return this.#me.name; }
    get parent() { return this.#me.parent; }
    get scene() { return this.#me.scene ?? this; }
    static {
      mine = (o) => o.#me;
      PROPS.forEach((name, prop) => {
        const yesNo = YES_NO.includes(name);
        const num = (m) => (m.last ? m.last.nums[prop] : host.num(m.id, prop));
        Object.defineProperty(this.prototype, name, {
          get: yesNo ? function () { return num(this.#me) !== 0; } : function () { return num(this.#me); },
          set(value) { set(this.#me, name, prop, value); },
        });
      });
    }
  }
  class Scene extends Clip {}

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
    host.begin();
    now = { m, name: "", fn: Class };
    try { making = m; new Class(); } catch (e) { fail(e, m); }
    now = before;
    // Its own constructor did not get as far as Clip's.
    if (!objects.has(id)) { making = m; new Base(); }
    making = null;
    const o = objects.get(id);
    look(o, m, given);
    if (parent && info.name) give(parent, info.name, instance(info.name));
    if (id !== 0 && METHODS.some((e) => typeof o[e] === "function")) ask({ do: "listen", id, on: true });
    return o;
  }

  /** Puts back what the fields of its class have hidden, and tells of it. */
  function look(o, m, given) {
    for (const name of Object.getOwnPropertyNames(o)) {
      const field = Object.getOwnPropertyDescriptor(o, name), was = given.find((g) => g[0] === name);
      if (ours.has(field.get) || !(was || has(Clip.prototype, name))) continue;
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
  function run(o, name, args) {
    const m = mine(o), before = now;
    try {
      const fn = o[name];
      if (typeof fn !== "function" || cut.has(fn)) return;
      host.begin();
      now = { m, name, fn };
      const answer = fn.apply(o, args);
      if (answer instanceof Promise) answer.then(undefined, (e) => fail(e, m));
    } catch (e) { fail(e, m); }
    now = before;
  }
  const isThere = (o) => o && !mine(o).last && !mine(o).away;

  // A step: these lists one after the other. A call that the engine stops ends step() as well, and the next step() goes
  // on behind it.
  const buttons = [], gone = [], fresh = [], late = [], calls = [], ends = [], order = [], all = [];
  let list = 0, at = 0;
  const plan = [
    [buttons, (b) => { const o = objects.get(b.id); if (o && mine(o).started) button(b); else late.push(b); }],
    [gone, (id) => {
      const o = objects.get(id);
      if (!o) return;
      const m = mine(o);
      m.last ??= ask({ do: "last", id });
      objects.delete(id);
      if (m.started) run(o, "onRemove", []);
    }],
    [fresh, objectOf],
    [order, (ids) => { all.length = 0; for (const id of ids) { const o = objects.get(id); if (o) all.push(o); } }],
    [fresh, (id) => { const o = objects.get(id); if (isThere(o)) { mine(o).started = true; run(o, "start", []); } }],
    // The mouse was already where they appeared.
    [late, button],
    [calls, call],
    [ends, ({ id, label }) => { const o = objects.get(id); if (isThere(o)) run(o, "onEnd", [label ?? undefined]); }],
    [all, (o) => { if (isThere(o) && mine(o).started) run(o, "update", [dt]); }],
  ];
  const dt = 1 / ask({ do: "rate" });

  function button({ id, kind }) { const o = objects.get(id); if (isThere(o) && mine(o).started) run(o, EVENTS[kind], []); }

  function call({ id, name }) {
    const o = objects.get(id);
    if (!isThere(o)) return;
    if (typeof o[name] === "function") return run(o, name, []);
    const { file } = mine(o), who = id === 0 ? "The scene" : file.replace(/^.*\/|\.clip\.json$/g, "");
    tell(`${who} has no method ${name}. ${ask({ do: "caller", id, name })} calls it.`, file);
  }

  function begin() {
    const { news, order: ids } = JSON.parse(host.step());
    for (const l of [buttons, gone, fresh, late, calls, ends, order]) l.length = 0;
    const come = new Set();
    for (const one of news) {
      const kind = Object.keys(one)[0], what = one[kind];
      if (kind === "new") come.add(what.id);
      else if (kind === "gone") { come.delete(what); gone.push(what); }
      else if (kind === "call") calls.push(what);
      else if (kind === "end") ends.push(what);
      else if (kind in EVENTS) buttons.push({ kind, id: what });
    }
    fresh.push(...come);
    if (ids) order.push(ids);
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
      while (at < items.length) work(items[at++]);
    }
    // Another scene has the number 0 too, so how this one was has to be known before.
    const scene = objects.get(0), was = ask({ do: "turn" });
    if (was && scene) mine(scene).last = was;
  }

  /** Gives the objects the classes that classOf has now. Their values stay. */
  function reload() {
    for (const o of objects.values()) {
      const Base = mine(o).id === 0 ? Scene : Clip, Class = host.classOf(mine(o).file) ?? Base;
      if (Class === Base || Class.prototype instanceof Base) Object.setPrototypeOf(o, Class.prototype);
    }
  }

  const gameMath = Object.freeze(Object.defineProperties({}, Object.getOwnPropertyDescriptors(Math)));
  for (const one of [Clip, Scene]) { Object.freeze(one.prototype); Object.freeze(one); }
  return { api: Object.freeze({ Clip, Scene, gameMath }), step, reload };
}
