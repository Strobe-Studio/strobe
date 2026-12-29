// The Preferences page. It is made from the list of settings in crates/strobe-core/src/settings.rs and knows no setting by its
// name: a row follows from its kind. Only what is many of a kind has views of its own: layouts, the keys of commands, and
// in src/models.tsx models and the keys for services.
import { Clipboard, computed, effect, type InputRef, type JSX, type KeyEvent, keymap, Scroll, signal, Text, untracked, View, type ViewRef } from "nsh";
import { ContextMenu, Input, Menu, Switch } from "nsh/base";
import { asBound, calledOf, type Command, FIXED, keysOf, keysSetting, recording, strokesOf, whoHas } from "./commands";
import { connect, doctor, installSkill, type Skill, skills } from "./door";
import { reveal } from "./files";
import { Icon } from "./icons";
import { Keys as ServiceKeys, Models, slotsWith } from "./models";
import { Swatch } from "./properties";
import { type Entry, got, isLayoutWritten, isOurs, keys, type Layout, layouts, list, type Mistake, models, putBack, removeLayout, renameLayout, type SettingKind, setSetting, settingsFolder, wordsOf, wrong } from "./settings";
import { attempt, project, scene, tell } from "./studio";
import { mineOf, openAt, openMistake, part, pickLayout, wanted, wantsField, wantsSearch } from "./tabs";
import { Button, Field, Item, POPUP, RING, Scrub } from "./ui";

/** The part with the lines for other programs. It has no setting. */
const CONNECT = "Connect an agent";
/** The part that ends with what Strobe sees, to copy. */
const GENERAL = "General";
/** The parts, in this order. One that has no setting does not show. */
const PARTS = [GENERAL, "Look", "Stage and grids", "Layouts", "Shortcuts", "Agents", CONNECT, "Models", "Keys", "Export"];
/** Narrower than this, the parts stand over the rows. */
const NARROW = 620;
/** From so many choices on they are in a menu. */
const MANY = 5;

export const Dim = (props: { children: string }) => <Text class="text-xs text-muted-foreground">{props.children}</Text>;
const capital = (word: string) => word.charAt(0).toUpperCase() + word.slice(1);
/** A value as a person says it. */
const said = (value: unknown): string => (Array.isArray(value) ? value.join(" × ") : value === true ? "on" : value === false ? "off" : String(value));

// ---- which place a row changes ----

/** The rows that show what this project has. The others show yours. */
const inProject = signal<Record<string, true>>({});
const isHere = (e: Entry) => e.place === "project" || (e.place === "both" && !!project() && !!inProject()[e.name]);
const written = (e: Entry) => (isHere(e) ? got(e.name)?.project : got(e.name)?.mine) ?? null;
/** What the row shows: what stands in its place, or else what counts without it. */
const valueOf = (e: Entry) => {
  const g = got(e.name);
  return (written(e) ?? (isHere(e) ? g?.mine : null))?.value ?? g?.usual;
};
/** Whether the file that a row changes cannot be read. Then nothing is written to it. */
export const isBroken = (file: string, here: boolean) => wrong().some((m) => !m.name && (here ? m.project : m.path === file));
const change = (name: string, value: unknown, here: boolean) => attempt(() => setSetting(name, value, here));

/** Opens the file that something stands in, at its line. */
const openIn = (file: string, here: boolean, line?: number | null) => openAt(here ? "strobe.yaml" : mineOf(file), line ?? null);

// ---- controls ----

/** One of a few things side by side. */
function Few(props: { label: string; value: string; of: string[]; onPick: (value: string) => void }) {
  return (
    <View class="flex-row gap-1">
      {props.of.map((o) => <Button label={capital(o)} hint={`${props.label} ${o}`} on={props.value === o} onPress={() => props.onPick(o)} />)}
    </View>
  );
}

function Many(props: { label: string; value: string; of: string[]; onPick: (value: string) => void }) {
  return (
    <Menu
      popupClass={POPUP}
      align="end"
      offset={4}
      trigger={
        <View role="button" accessibilityLabel={props.label} accessibilityValue={{ text: props.value }} class={`h-7 pl-2.5 pr-1.5 flex-row items-center gap-1 rounded-md bg-muted hover:bg-accent ${RING}`}>
          <Text class="text-sm text-foreground">{capital(props.value)}</Text>
          <Icon name="down" size={14} />
        </View>
      }
    >
      {props.of.map((o) => <Item label={capital(o)} onSelect={() => props.onPick(o)} />)}
    </Menu>
  );
}

/** A number to drag. Small ranges go in small steps. */
function Number_(props: { label: string; value: number; min: number; max: number; whole: boolean; onPick: (value: number) => void }) {
  return (
    <View class="shrink-0 min-w-10">
      <Scrub label={props.label} value={props.value} min={props.min} max={props.max} step={props.whole ? 1 : props.max - props.min <= 2 ? 0.01 : 0.5} digits={props.whole ? 0 : 2} onCommit={props.onPick} />
    </View>
  );
}

/** What changes a value of this kind. */
function Control(props: { kind: SettingKind; name: string; label: string; value: unknown; onPick: (value: unknown) => void }) {
  // A row keeps its kind for good.
  const k = untracked(() => props.kind);
  const number = () => props.value as number;
  const size = () => props.value as [number, number];
  switch (k.is) {
    case "yesno":
      return (
        <Switch
          checked={props.value === true}
          accessibilityLabel={props.label}
          onChange={({ checked }) => props.onPick(checked)}
          class={`rounded-full ${RING}`}
          trackClass="h-[18px] w-8 p-0.5 rounded-full bg-accent checked:bg-primary"
          thumbClass="size-3.5 rounded-full bg-foreground checked:bg-primary-foreground checked:translate-x-3.5"
        />
      );
    case "number":
      return <Number_ label={props.label} value={number()} min={k.min} max={k.max} whole={k.whole} onPick={props.onPick} />;
    case "color":
      return <View class="w-[184px]"><Swatch label={props.label} value={props.value === "none" ? null : (props.value as string)} canBeNone={k.none} onPick={props.onPick} /></View>;
    case "choice":
      return k.of.length < MANY ? <Few label={props.label} value={props.value as string} of={k.of} onPick={props.onPick} /> : <Many label={props.label} value={props.value as string} of={k.of} onPick={props.onPick} />;
    case "words":
      return <View class="w-[184px]"><Field label={props.label} value={props.value as string} wanted={wantsField() === props.name} onCommit={props.onPick} /></View>;
    case "size":
      return (
        <View class="flex-row items-center gap-2">
          <Number_ label={`${props.label} Width`} value={size()[0]} min={k.min} max={k.max} whole onPick={(w) => props.onPick([w, size()[1]])} />
          <Dim>×</Dim>
          <Number_ label={`${props.label} Height`} value={size()[1]} min={k.min} max={k.max} whole onPick={(h) => props.onPick([size()[0], h])} />
        </View>
      );
    case "part": {
      const none = computed(() => props.value === "none");
      return (
        <View class="flex-row items-center gap-2">
          {none() ? null : <Number_ label={props.label} value={number()} min={k.min} max={k.max} whole={false} onPick={props.onPick} />}
          <Button label="None" hint={`${props.label} None`} on={none()} onPress={() => props.onPick(none() ? Math.round((k.min + k.max) * 50) / 100 : "none")} />
        </View>
      );
    }
    // These are only in models and keys, which have views of their own.
    case "command":
    case "free":
    case "key":
      return null;
    case "keys":
      return <Keys name={props.name} label={props.label} keys={strokesOf(props.value).map(asBound)} />;
  }
}

// ---- keys ----

/** What nsh calls the keys that have a name. */
const NAMES: Record<string, string> = {
  " ": "space", ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right", Enter: "enter", Escape: "escape", Tab: "tab", Backspace: "backspace", Delete: "delete",
  Insert: "insert", Home: "home", End: "end", PageUp: "pageup", PageDown: "pagedown",
};
/** Keys that are told by their place, and what they type without Shift. */
const PLACES: Record<string, string> = {
  Slash: "/", Backslash: "\\", BracketLeft: "[", BracketRight: "]", Semicolon: ";", Quote: "'", Comma: ",", Period: ".", Backquote: "`", Equal: "plus", Minus: "minus",
};
/** The same by what they type with Shift, for when the place is not known. */
const SHIFTED: Record<string, string> = {
  "?": "/", "|": "\\", "{": "[", "}": "]", ":": ";", '"': "'", "<": ",", ">": ".", "~": "`", "+": "plus", "=": "plus", _: "minus", "-": "minus", "!": "1", "@": "2", "#": "3", $: "4", "%": "5", "^": "6", "&": "7", "*": "8", "(": "9", ")": "0",
};
const HELD = ["Control", "Shift", "Alt", "AltGraph", "Meta", "CapsLock", "NumLock", "Unidentified"];

/** The keys that were pressed, as a setting has them. */
function strokeOf(e: KeyEvent): string {
  const key = NAMES[e.key] ?? (/^[a-z]$/i.test(e.key) ? e.key.toLowerCase() : (/^(?:Key|Digit)(\w)$/.exec(e.code)?.[1].toLowerCase() ?? PLACES[e.code] ?? SHIFTED[e.key] ?? e.key.toLowerCase()));
  const m = e.modifiers;
  return `${m.control || m.platform ? "ctrl+" : ""}${m.shift ? "shift+" : ""}${m.alt ? "alt+" : ""}${key}`;
}

/** The keys of a command. A press on them takes the next stroke. */
function Keys(props: { name: string; label: string; keys: string[] }) {
  /** Keys that something else has. */
  const taken = signal<{ keys: string; by: { name: string; called: string; keys: string[] } } | null>(null);
  const refused = signal("");
  const on = computed(() => recording() === props.name);
  let area: ViewRef | undefined;
  effect(() => {
    if (on()) setTimeout(() => area?.focus());
  });
  const leave = () => recording() === props.name && recording.set(null);
  const give = (value: unknown) => {
    try {
      setSetting(props.name, value);
      leave();
    } catch (e) {
      // It goes on listening, for other keys.
      refused.set(e instanceof Error ? e.message : String(e));
    }
  };
  const press = (e: KeyEvent) => {
    if (e.repeat || HELD.includes(e.key)) return;
    const keys = strokeOf(e);
    if (keys === "escape") return leave();
    if (keys === "backspace") return give("none");
    const by = whoHas(keys, props.name);
    if (!by) return give(keys);
    leave();
    taken.set({ keys, by });
  };
  const useHere = () => {
    const { keys, by } = taken()!;
    const left = by.keys.filter((k) => k !== keys);
    taken.set(null);
    attempt(() => {
      setSetting(by.name, left.length ? left : "none");
      setSetting(props.name, keys);
    });
  };
  return (
    <View class="shrink flex-row flex-wrap items-center justify-end gap-2">
      {taken() ? (
        <View class="flex-row items-center gap-2">
          <Text class="text-sm text-foreground">{`${keymap.label(asBound(taken()!.keys))} is ${taken()!.by.called}. Use it here?`}</Text>
          <Button label="Use it here" main onPress={useHere} />
          <Button label="Leave it" onPress={() => taken.set(null)} />
        </View>
      ) : on() ? (
        <View class="flex-row items-center gap-2">
          {refused() ? <Text class="text-sm text-primary">{refused()}</Text> : null}
          <View ref={(r: ViewRef) => (area = r)} testID="press-keys" accessibilityLabel="Press the new keys" focusable captureKeys="all" onKeyDown={press} onBlur={leave} class="h-7 px-2.5 justify-center rounded-md bg-input outline outline-1 outline-ring">
            <Text class="text-sm text-foreground">Press the new keys</Text>
          </View>
        </View>
      ) : (
        <View
          role="button"
          accessibilityLabel={`Keys for ${props.label}`}
          accessibilityValue={{ text: props.keys.map((k) => keymap.label(k)).join(", ") || "none" }}
          onPress={() => (refused.set(""), recording.set(props.name))}
          class={`h-7 min-w-10 px-2.5 items-center justify-center rounded-md hover:bg-muted ${RING}`}
        >
          <Text class="text-sm" classList={{ "text-foreground": !!props.keys.length, "text-muted-foreground": !props.keys.length }}>{props.keys.map((k) => keymap.label(k)).join(", ") || "None"}</Text>
        </View>
      )}
    </View>
  );
}

// ---- rows ----

/** Mistakes in the engine's words. */
export function Mistakes(props: { of: Mistake[] }) {
  return (
    <View>
      {props.of.map((m) => (
        <View role="alert" accessibilityLabel={wordsOf(m)} class="my-1 pl-3 pr-2 py-1.5 flex-row items-center gap-3 rounded-md bg-input">
          <Icon name="warn" size={14} class="tint-primary" />
          <Text class="flex-1 min-w-0 text-sm text-foreground">{wordsOf(m)}</Text>
          <Button label={m.path === "keys.yaml" ? "Show the file" : "Open the file"} onPress={() => openMistake(m)} />
        </View>
      ))}
    </View>
  );
}

/** A row: a dot when it is changed, what it is, and what changes it. */
function Row(props: { name: string; says: string; changed: boolean; off?: boolean; onBack: () => void; onOpen: () => void; below?: JSX.Element; children?: JSX.Element }) {
  return (
    <ContextMenu
      popupClass={POPUP}
      trigger={
        <View testID={props.name} class="min-h-10 py-1 flex-row items-center rounded-md" classList={{ "opacity-50": !!props.off }}>
          <View class="shrink-0 w-6 self-stretch items-center justify-center">
            {props.changed ? (
              <View role="button" accessibilityLabel={`Put back: ${props.says}`} accessibilityState={{ disabled: !!props.off }} onPress={() => !props.off && props.onBack()} class={`h-6 w-6 items-center justify-center rounded-md hover:bg-muted ${RING}`}>
                <View class="size-1.5 rounded-full bg-primary" />
              </View>
            ) : null}
          </View>
          <View class="flex-1 min-w-0 pr-4 gap-0.5">
            <Text class="text-sm text-foreground">{props.says}</Text>
            {props.below}
          </View>
          <View class="shrink-0 max-w-[70%] pr-1 flex-row items-center justify-end" style={{ pointerEvents: props.off ? "none" : "auto" }}>{props.children}</View>
        </View>
      }
    >
      <Item label="Put back" off={!props.changed || !!props.off} onSelect={props.onBack} />
      <Item label="Copy its name" onSelect={() => void Clipboard.writeText(props.name)} />
      <Item label="Open the file" onSelect={props.onOpen} />
    </ContextMenu>
  );
}

/** Whose value a row changes. */
function Whose(props: { entry: Entry }) {
  const here = () => isHere(props.entry);
  const pick = (project: boolean) => inProject.update(({ [props.entry.name]: _, ...rest }) => (project ? { ...rest, [props.entry.name]: true } : rest));
  const one = (label: string, on: () => boolean, dim: () => boolean, project: boolean) => (
    <View role="button" accessibilityLabel={`${label}: ${props.entry.about}`} accessibilityState={{ selected: on() }} onPress={() => pick(project)} class={`h-5 px-1.5 justify-center rounded hover:bg-accent ${RING}`} classList={{ "bg-muted": on() }}>
      <Text class="text-xs" classList={{ "text-foreground": on(), "text-muted-foreground": !on(), "opacity-60": dim() }}>{label}</Text>
    </View>
  );
  return (
    <View class="flex-row -ml-1.5">
      {one("Mine", () => !here(), () => false, false)}
      {one("This project", here, () => !got(props.entry.name)?.project, true)}
    </View>
  );
}

function SettingRow(props: { entry: Entry }) {
  const e = untracked(() => props.entry);
  const value = computed(() => valueOf(e), { equals: (a, b) => JSON.stringify(a) === JSON.stringify(b) });
  const both = computed(() => e.place === "both" && !!project());
  const ownScene = computed(() => e.scenes && !!scene());
  const off = computed(() => isBroken(e.in, isHere(e)));
  const wrongs = computed(() => wrong().filter((m) => m.name === e.name));
  /** Where the value comes from, when it is not the default. */
  const from = computed(() => {
    const g = got(e.name);
    if (both() && !isHere(e) && g?.project) return `This project uses ${said(g.project.value)}.`;
    // With the switch on the row, the dot and the switch already say whose it is.
    const words = written(e) ? (both() ? "" : isHere(e) ? "This project" : "Mine") : isHere(e) && g?.mine ? "Mine" : "";
    return ownScene() ? [words, "The open scene has its own"].filter(Boolean).join(". ") : words;
  });
  const back = () => attempt(() => putBack(e.name, isHere(e)));
  // Nothing written is the same as no words.
  const pick = (v: unknown) => !off() && (e.kind.is === "words" && v === "" ? back() : change(e.name, v, isHere(e)));
  return (
    <View>
      {wrongs().length ? <Mistakes of={wrongs()} /> : null}
      <Row
        name={e.name}
        says={e.about}
        changed={!!written(e)}
        off={off()}
        onBack={back}
        onOpen={() => openIn(e.in, isHere(e), written(e)?.line)}
        below={both() || from() ? <View class="flex-row flex-wrap items-center gap-2">{both() ? <Whose entry={e} /> : null}{from() ? <Dim>{from()}</Dim> : null}</View> : null}
      >
        <Control kind={e.kind} name={e.name} label={e.about} value={value()} onPick={pick} />
      </Row>
    </View>
  );
}

function CommandRow(props: { command: Command }) {
  const c = untracked(() => props.command);
  const name = keysSetting(c.id);
  const mine = computed(() => got(name)?.mine ?? null);
  const wrongs = computed(() => wrong().filter((m) => m.name === name));
  const file = () => got(name)?.in ?? "";
  return (
    <View>
      {wrongs().length ? <Mistakes of={wrongs()} /> : null}
      <Row name={name} says={calledOf(c)} changed={!!mine()} off={isBroken(file(), false)} onBack={() => attempt(() => putBack(name))} onOpen={() => openIn(file(), false, mine()?.line)}>
        <Keys name={name} label={calledOf(c)} keys={keysOf(c.id)} />
      </Row>
    </View>
  );
}

/** A small drawing of a layout: the panel, and one page or two. */
function Drawing(props: { of: Layout }) {
  const left = () => (props.of.split === "none" ? 1 : props.of.split);
  const panel = () => <View class="rounded-sm bg-chart-3" style={{ width: Math.round(props.of.width / 22) }} />;
  return (
    <View class="h-9 w-14 p-1 flex-row gap-0.5 rounded-md bg-sidebar">
      {props.of.panel === "left" ? panel() : null}
      <View class="rounded-sm bg-accent" style={{ flexGrow: left(), flexBasis: 0 }} />
      {props.of.split === "none" ? null : <View class="rounded-sm bg-accent" style={{ flexGrow: 1 - left(), flexBasis: 0 }} />}
      {props.of.panel === "right" ? panel() : null}
    </View>
  );
}

function LayoutRow(props: { layout: Layout }) {
  const name = untracked(() => props.layout.name);
  const naming = signal(false);
  const ours = isOurs(name);
  const own = computed(() => isLayoutWritten(name));
  const file = () => got(`layouts.${name}.panel`)?.in ?? "layouts.yaml";
  const off = computed(() => isBroken(file(), false));
  const button = (label: string, act: () => void) => <Button label={label} hint={`${label} ${name}`} off={off() && label !== "Use"} onPress={act} />;
  return (
    <View testID={`layouts.${name}`} class="min-h-12 py-1 flex-row items-center">
      <View class="w-6 items-center">{ours && own() ? <View class="size-1.5 rounded-full bg-primary" /> : null}</View>
      <Drawing of={props.layout} />
      <View class="flex-1 min-w-0 px-3">
        {naming() ? (
          <View class="flex-row"><Field label={`New name for ${name}`} value={name} autoFocus onCommit={(to) => to && attempt(() => renameLayout(name, to))} onLeave={() => naming.set(false)} /></View>
        ) : (
          <Text class="text-sm text-foreground truncate">{name}</Text>
        )}
      </View>
      <View class="shrink-0 pr-1 flex-row gap-1">
        {button("Use", () => pickLayout(name))}
        {ours ? null : button("Rename", () => naming.set(true))}
        {ours ? (own() ? button("Put back", () => attempt(() => removeLayout(name))) : null) : button("Remove", () => attempt(() => removeLayout(name)))}
      </View>
    </View>
  );
}

// ---- connecting an agent ----

/** Something to paste elsewhere. */
function ToCopy(props: { what: string; says: string; text: string }) {
  const copied = signal(false);
  const copy = async () => {
    await Clipboard.writeText(props.text);
    copied.set(true);
    setTimeout(() => copied.set(false), 1500);
  };
  return (
    <View class="mt-1.5 gap-1">
      <Dim>{props.says}</Dim>
      <View class="pl-3 pr-1.5 py-1.5 flex-row items-start gap-2 rounded-md bg-input">
        <Text class="flex-1 min-w-0 self-center font-mono text-xs text-foreground">{props.text}</Text>
        <Button label={copied() ? "Copied" : "Copy"} hint={`Copy ${props.what}`} onPress={() => void copy()} />
      </View>
    </View>
  );
}

const isToDo = (s: Skill) => s.state === "older" || (s.state === "missing" && !s.reads);
const standing = (s: Skill) => {
  if (s.state === "missing") return s.reads ? `Reads the one in ${s.reads}` : "Not installed";
  return { installed: "Installed", older: "Older", changed: "Changed by hand", link: "A link, left as it is" }[s.state];
};

/** The agents on this computer, and whether they know about Strobe. */
function Telling() {
  // Looked up again each time the page opens.
  const found = signal<Skill[]>([]);
  const look = () => attempt(() => found.set(skills().filter((s) => s.here)));
  const install = (over?: string) => {
    attempt(() => installSkill(over));
    look();
  };
  look();
  return (
    <View testID="connect.skill">
      <View class="flex-row items-center gap-2">
        <Text class="flex-1 min-w-0 text-sm font-semibold text-foreground">Tell your agents about Strobe</Text>
        {found().length ? <Button label="Install" hint="Install the skill" main={found().some(isToDo)} off={!found().some(isToDo)} onPress={() => install()} /> : null}
      </View>
      <Dim>{found().length ? "A short skill in each one's own folder. Then they know what Strobe is, in any folder." : "No agent was found on this computer."}</Dim>
      {found().map((s, i) => (
        <View classList={{ "mt-1.5": i === 0 }} testID={`skill.${s.name}`} class="min-h-8 pl-3 flex-row items-center gap-3">
          <Text class="w-24 shrink-0 text-sm text-foreground">{s.title}</Text>
          <Text class="flex-1 min-w-0 text-sm text-muted-foreground truncate">{standing(s)}</Text>
          {s.state === "changed" ? <Button label="Write over it" hint={`Write over the skill for ${s.title}`} onPress={() => install(s.name)} /> : null}
        </View>
      ))}
    </View>
  );
}

function Connecting() {
  return (
    <View class="pl-6 pr-1 pt-2 gap-5">
      <Telling />
      <Text class="text-sm text-foreground">Any agent that speaks MCP or can run a command can use Strobe.</Text>
      {lines().found === "path" ? null : (
        <Text class="-mt-3 text-sm text-primary">
          {lines().found === "beside" ? "The command strobe is not on your PATH, so its whole path stands in the lines." : "The command strobe is not on your PATH. Install the strobe command first, or put its whole path in the place of strobe."}
        </Text>
      )}
      {lines().agents.map((a) => (
        <View testID={`connect.${a.name}`}>
          <Text class="text-sm font-semibold text-foreground">{a.title}</Text>
          <ToCopy what={`the command for ${a.title}`} says={a.then ? `Type this in a terminal, then ${a.then}` : "Type this in a terminal"} text={a.command} />
          <ToCopy what={`the lines for ${a.title}`} says={`Or put this into ${a.file}`} text={a.lines} />
        </View>
      ))}
      <View testID="connect.other">
        <Text class="text-sm font-semibold text-foreground">Another agent</Text>
        <ToCopy what="the command for another agent" says="Have it start this as an MCP server: the command, and the argument mcp" text={`${lines().program} mcp`} />
      </View>
    </View>
  );
}

// ---- when something does not work ----

const DOCTOR = "Something does not work? Copy what Strobe sees.";

/** Copies what strobe doctor says. It sends nothing. */
function Doctor() {
  const state = signal<"" | "looks" | "copied">("");
  const copy = async () => {
    if (state() === "looks") return;
    state.set("looks");
    try {
      if ((await Clipboard.writeText(await doctor())) === "failed") throw new Error("The clipboard did not take it. Try again.");
      state.set("copied");
      setTimeout(() => state() === "copied" && state.set(""), 1500);
    } catch (e) {
      state.set("");
      tell(e instanceof Error ? e.message : String(e));
    }
  };
  return (
    <View testID="doctor" class="mt-3 pl-6 pr-1 min-h-10 py-1 flex-row items-center gap-4">
      <View class="flex-1 min-w-0 gap-0.5">
        <Text class="text-sm text-foreground">{DOCTOR}</Text>
        <Dim>Without your keys and without anything out of your project. Nothing is sent.</Dim>
      </View>
      <Button label={state() === "copied" ? "Copied" : state() === "looks" ? "Looking…" : "Copy"} hint="Copy what Strobe sees" off={state() === "looks"} onPress={() => void copy()} />
    </View>
  );
}

// ---- the page ----

const words = computed(() => wanted().trim().toLowerCase());
const has = (...texts: string[]) => texts.some((t) => t.toLowerCase().includes(words()));
const alike = (a: { length: number }, b: { length: number }) => JSON.stringify(a) === JSON.stringify(b);

const first = (name: string) => name.split(".")[0];
/** Whether a part has the settings with this first word. */
const holds = (p: string, word: string) => list().settings.some((e) => e.part === p && first(e.name) === word);
/** Whether a setting has a free name, or is about something that has. Those have rows of their own. */
const isForMany = (e: Entry) => e.name.includes("*") || first(e.name) === "models";
const partsNow = computed(() => PARTS.filter((p) => p === CONNECT || list().settings.some((e) => e.part === p)), { equals: alike });
const rowsOf = (p: string) => list().settings.filter((e) => e.part === p && !isForMany(e) && has(e.name, e.about));
/** Whether this part has the keys of commands, or the layouts: a setting with free names of that kind. */
const hasCommands = (p: string) => list().settings.some((e) => e.part === p && isForMany(e) && e.kind.is === "keys");
const hasLayouts = (p: string) => holds(p, "layouts");
const hasModels = (p: string) => holds(p, "models") && !!slotsWith(has).length;
const hasKeys = (p: string) => holds(p, "keys") && (has("keys", "key") || keys().some((k) => has(k)));
const commandsOf = (p: string) => (hasCommands(p) ? FIXED.filter((c) => has(calledOf(c), keysSetting(c.id))) : []);
const layoutsOf = (p: string) => (hasLayouts(p) ? layouts().filter((l) => has(l.name, `layouts.${l.name}`)).map((l) => l.name) : []);
const hasDoctor = (p: string) => p === GENERAL && has(DOCTOR, "doctor");
const isFound = (p: string) => hasDoctor(p) || (p === CONNECT && has(CONNECT, "MCP", "skill", ...lines().agents.map((a) => a.title))) || !!rowsOf(p).length || !!commandsOf(p).length || !!layoutsOf(p).length || hasModels(p) || hasKeys(p);

/** How agents are connected. It is looked up again each time the page opens. */
const lines = signal(connect());

/** The mistakes that stand over a whole part: those of files that cannot be read, and those about no row. */
function mistakesOver(p: string) {
  const all = list().settings;
  const rows = new Set([...all.map((e) => e.name), ...FIXED.map((c) => keysSetting(c.id))]);
  return wrong().filter((m) => {
    const isIn = (e: Entry) => (m.project ? e.place !== "mine" : e.in === m.path);
    if (!m.name) return all.some((e) => e.part === p && isIn(e));
    // What makes pictures says it where it stands. Of a slot that there is not, it is said here.
    if (rows.has(m.name) || models().some((s) => `${m.name}.`.startsWith(`models.${s.slot}.`))) return false;
    return (all.find((e) => first(e.name) === first(m.name!)) ?? all.find(isIn))?.part === p;
  });
}

const Heading = (props: { children: string }) => <Text class="pl-6 pt-4 pb-1 text-xs font-semibold text-muted-foreground">{props.children}</Text>;

/** One part with its rows. */
function Part(props: { name: string; titled: boolean }) {
  const p = untracked(() => props.name);
  const over = computed(() => mistakesOver(p), { equals: alike });
  const rows = computed(() => rowsOf(p), { equals: alike });
  const commands = computed(() => commandsOf(p), { equals: (a, b) => a.map((c) => c.id).join() === b.map((c) => c.id).join() });
  const menus = computed(() => [...new Set(commands().map((c) => c.menu))], { equals: alike });
  const names = computed(() => layoutsOf(p), { equals: alike });
  // Asked in the view itself, each change would build them anew, and what is open in them would close.
  const withModels = computed(() => hasModels(p));
  const withKeys = computed(() => hasKeys(p));
  const withDoctor = computed(() => hasDoctor(p));
  return (
    <View accessibilityLabel={p}>
      {props.titled ? <Heading>{p}</Heading> : null}
      {over().length ? <Mistakes of={over()} /> : null}
      {p === CONNECT ? <Connecting /> : null}
      {withModels() ? <Models find={has} /> : null}
      {withKeys() ? <ServiceKeys find={(...t) => has("keys", "key", ...t)} /> : null}
      <Each of={rows()} key={(e) => e.name}>
        {(e, i) => (
          // Rows about one thing stand together.
          <View classList={{ "mt-3": i() > 0 && first(rows()[i() - 1]?.name ?? "") !== first(e().name) }}><SettingRow entry={e()} /></View>
        )}
      </Each>
      <Each of={names()}>{(n) => (layouts().some((l) => l.name === n()) ? <LayoutRow layout={layouts().find((l) => l.name === n())!} /> : null)}</Each>
      {hasCommands(p) && commands().length && !words() ? (
        <Text class="pl-6 pb-1 text-sm text-muted-foreground">Press the keys to change them. Escape leaves them as they are, Backspace takes them away. A plain letter does not work while you write.</Text>
      ) : null}
      <Each of={menus()}>
        {(m) => (
          <View>
            <Heading>{m()}</Heading>
            <Each of={commands().filter((c) => c.menu === m())} key={(c) => c.id}>{(c) => <CommandRow command={c()} />}</Each>
          </View>
        )}
      </Each>
      {withDoctor() ? <Doctor /> : null}
    </View>
  );
}

function Search() {
  let field: InputRef | undefined;
  effect(() => {
    wantsSearch();
    // A setting's own field may have the cursor instead.
    if (untracked(wantsField)) setTimeout(() => wantsField.set(null), 200);
    else setTimeout(() => field?.focus());
  });
  return (
    <View class="h-9 px-3 flex-row items-center gap-2.5 rounded-lg bg-input">
      <Icon name="search" />
      <Input
        ref={(r: InputRef) => (field = r)}
        testID="find-setting"
        class="h-9 flex-1 text-sm text-foreground placeholder:text-muted-foreground"
        accessibilityLabel="Find a setting"
        placeholder="Find a setting or a command"
        value={wanted()}
        onChange={({ value }) => wanted.set(value)}
        onKeyPress={({ key }) => key === "Escape" && wanted.set("")}
      />
    </View>
  );
}

export function Preferences() {
  const width = signal(1000);
  const narrow = computed(() => width() < NARROW);
  const shown = computed(() => (words() ? partsNow().filter(isFound) : partsNow().filter((p) => p === (partsNow().includes(part()) ? part() : partsNow()[0]))), { equals: alike });
  const looking = computed(() => !!words());
  const show = () => attempt(() => reveal(settingsFolder()));
  return (
    <View accessibilityLabel="Preferences" class="flex-1 min-h-0 px-6 items-center" onLayout={({ bounds }) => width.set(bounds.size.width)}>
      <View class="flex-1 min-h-0 w-full max-w-[760px] pt-6 gap-4">
        <Search />
        <View class="flex-1 min-h-0" classList={{ "flex-row gap-4": !narrow(), "gap-2": narrow() }}>
          <View role="tablist" accessibilityLabel="Parts" class="shrink-0" classList={{ "w-[152px] gap-0.5": !narrow(), "flex-row flex-wrap gap-0.5": narrow() }}>
            {partsNow().map((p) => (
              <View
                role="button"
                accessibilityLabel={p}
                accessibilityState={{ selected: !looking() && shown()[0] === p }}
                onPress={() => (wanted.set(""), part.set(p))}
                class={`h-7 px-2.5 justify-center rounded-md hover:bg-muted ${RING}`}
                classList={{ "bg-accent hover:bg-accent": !looking() && shown()[0] === p }}
              >
                <Text class="text-sm" classList={{ "text-foreground": looking() || shown()[0] === p, "text-muted-foreground": !looking() && shown()[0] !== p }}>{p}</Text>
              </View>
            ))}
          </View>
          <Scroll class="flex-1 min-w-0 min-h-0" accessibilityLabel="Settings">
            <View class="pb-6">
              <Each of={shown()}>{(p) => <Part name={p()} titled={looking()} />}</Each>
              {shown().length ? null : <Text class="pl-6 pt-2 text-sm text-muted-foreground">Nothing has these words. Try fewer.</Text>}
            </View>
          </Scroll>
        </View>
        <View class="shrink-0 pb-3 flex-row items-center gap-3">
          <Text class="flex-1 min-w-0 text-xs text-muted-foreground truncate">{`Your files lie in ${list().folder}`}</Text>
          <Button label="Show in file manager" onPress={show} />
        </View>
      </View>
    </View>
  );
}
