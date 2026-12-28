// The parts Models and Keys of the Preferences: what makes pictures, video and sound for you, and the keys for it. Their
// files are settings like the others, and what is wrong in them is found by crates/strobe-core/src/models.rs.
import { batch, Clipboard, computed, Image, type InputRef, linkedSignal, signal, Text, untracked, View } from "nsh";
import { Input, Menu } from "nsh/base";
import { openPath } from "nsh/desktop";
import { reveal } from "./files";
import { Icon } from "./icons";
import { Dim, isBroken, Mistakes } from "./preferences";
import { type Got, got, keys, list, type Mistake, type Model, models, notes, playFile, putBack, quoted, removeAll, renameAll, setSetting, setSettingText, stopTry, type Tried, tryModel, wordsOf, wrong } from "./settings";
import { attempt, tell } from "./studio";
import { Button, Field, IconButton, Item, POPUP, RING } from "./ui";

const MODELS = "models.yaml";
const KEYS = "keys.yaml";
const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
const words = (name: string) => String(got(name)?.mine?.value ?? "");
const FIELD = "min-w-0 rounded-md bg-input text-sm text-foreground placeholder:text-muted-foreground";

// ---- keys ----

/** Where a key is written. It shows dots, and is empty again after Enter. */
function KeyField(props: { name: () => string; label: string; autoFocus?: boolean; onDone?: () => void }) {
  const draft = signal("");
  const save = () => {
    const [key, name] = [draft().trim(), props.name().trim()];
    draft.set("");
    if (!key) return;
    if (!name || name.includes('"')) return tell("Give the key a name first, without quotes.");
    attempt(() => {
      setSetting(`keys.${quoted(name)}`, key);
      props.onDone?.();
    });
  };
  return (
    <Input masked autoCorrect={false} autoCapitalize="none" autoFocus={props.autoFocus} class={`h-7 flex-1 px-2 ${FIELD}`} accessibilityLabel={props.label} placeholder="The key, then Enter" value={draft()} onChange={({ value }) => draft.set(value)} onSubmit={save} />
  );
}

/** A name and a key. */
function NewKey(props: { label: string; onDone?: (name: string) => void }) {
  const name = signal("");
  return (
    <View class="flex-1 min-w-0 flex-row items-center gap-2">
      <Input autoCorrect={false} autoCapitalize="none" class={`h-7 w-[150px] px-2 ${FIELD}`} accessibilityLabel={`Name of the ${props.label}`} placeholder="A name" value={name()} onChange={({ value }) => name.set(value)} />
      <KeyField name={name} label={`The ${props.label}`} onDone={() => (props.onDone?.(name().trim()), name.set(""))} />
    </View>
  );
}

const plain = (key: string) => key.slice("keys.".length).replace(/^"|"$/g, "");

function KeyRow(props: { name: string }) {
  const name = untracked(() => props.name);
  const replacing = signal(false);
  const called = plain(name);
  return (
    <View testID={name} class="min-h-10 pl-6 pr-1 flex-row items-center gap-3">
      <View class="flex-1 min-w-0 gap-0.5">
        <Text class="text-sm text-foreground truncate">{called}</Text>
        <Dim>{String(got(name)?.value ?? "")}</Dim>
      </View>
      {replacing() ? <View class="w-[220px] flex-row"><KeyField name={() => called} label={`New key for ${called}`} autoFocus onDone={() => replacing.set(false)} /></View> : null}
      <Button label={replacing() ? "Leave it" : "Replace"} hint={replacing() ? `Leave ${called}` : `Replace ${called}`} off={isBroken(KEYS, false)} onPress={() => replacing.update((r) => !r)} />
      {got(name)?.mine ? <Button label="Remove" hint={`Remove ${called}`} off={isBroken(KEYS, false)} onPress={() => attempt(() => putBack(name))} /> : null}
    </View>
  );
}

export function Keys(props: { find: (...texts: string[]) => boolean }) {
  const found = computed(() => keys().filter((k) => props.find(k)), { equals: same });
  return (
    <View>
      <Text class="pl-6 pb-2 text-sm text-muted-foreground">Keys for services, by names of your own. Nobody is shown a key, and none goes into a project.</Text>
      <Each of={found()}>{(k) => <KeyRow name={k()} />}</Each>
      <View class="mt-3 pl-6 pr-1 flex-row items-center gap-3">
        <Text class="text-sm text-foreground">New key</Text>
        <NewKey label="new key" />
      </View>
    </View>
  );
}

// ---- one entry ----

type Shape = { name: string; label: string; hint: string; is: "words" | "number" | "lines" | "as" };
const field = (name: string, label: string, hint = "", is: Shape["is"] = "words"): Shape => ({ name, label, hint, is });
/** What an entry of each kind has. The second list is folded. */
const FIELDS: Record<"url" | "comfy" | "run", [Shape[], Shape[]]> = {
  url: [
    [field("url", "Address", "https://"), field("model", "Model", "as the service calls it")],
    [
      field("as", "Sent as", "", "as"),
      field("send", "What is sent", 'model: "{model}"\nprompt: "{prompt}"', "lines"),
      field("headers", "Headers", 'Authorization: "Bearer {key}"', "lines"),
      field("result", "Where the result is", "such as data.*.url"),
      field("later.id", "Later: the number", "such as id"),
      field("later.ask", "Later: ask at", "https://…/{id}"),
      field("later.done", "Later: it is done", "status = finished"),
      field("later.failed", "Later: it failed", "status = failed"),
      field("later.why", "Later: the reason", "such as error.message"),
      field("later.every", "Later: seconds", "5, between two questions", "number"),
    ],
  ],
  comfy: [[field("comfy", "Address", "http://127.0.0.1:8188"), field("workflow", "Workflow", "a file beside models.yaml"), field("fill", "What goes where", "prompt: 6.text", "lines")], []],
  run: [[field("run", "Program", "/home/me/tools/cutout.py, or a list", "lines")], []],
};
const KIND = { url: "Web address", comfy: "ComfyUI", run: "Program" };
const aboutOf = (name: string) => list().settings.find((e) => e.name === `models.*.*.${name}`)?.about ?? name;

/** Several lines of YAML. They are written when they are left. */
function Lines(props: { label: string; value: string; hint: string; onCommit: (text: string) => void }) {
  const draft = linkedSignal(() => props.value);
  const rows = () => Math.min(12, Math.max(2, (draft() || props.hint).split("\n").length));
  return (
    <Input
      multiline
      autoCorrect={false}
      autoCapitalize="none"
      class={`flex-1 px-2 py-1 font-mono text-xs ${FIELD}`}
      style={{ height: rows() * 18 + 10 }}
      accessibilityLabel={props.label}
      placeholder={props.hint}
      value={draft()}
      onChange={({ value }) => draft.set(value)}
      onBlur={() => draft().trimEnd() !== props.value && props.onCommit(draft())}
    />
  );
}

const Labelled = (props: { label: string; children?: unknown }) => (
  <View class="min-h-8 flex-row items-start gap-2">
    <Text class="w-[132px] shrink-0 pt-1 text-sm text-muted-foreground">{props.label}</Text>
    <View class="flex-1 min-w-0 min-h-7 flex-row items-center gap-1">{props.children as never}</View>
  </View>
);

function EntryField(props: { path: string; of: string; shape: Shape; texts: Record<string, string> }) {
  const [path, s] = untracked(() => [props.path, props.shape]);
  const name = `${path}.${s.name}`;
  const label = `${s.label} of ${untracked(() => props.of)}`;
  const write = (value: string) => attempt(() => (value ? setSetting(name, value) : putBack(name)));
  return (
    <Labelled label={s.label}>
      {s.is === "lines" ? (
        <Lines label={label} value={props.texts[s.name] ?? ""} hint={s.hint} onCommit={(text) => attempt(() => setSettingText(name, text))} />
      ) : s.is === "as" ? (
        <View class="flex-row gap-1">{["json", "form"].map((o) => <Button label={o === "json" ? "JSON" : "Form"} hint={`${label} ${o}`} on={(words(name) || "json") === o} onPress={() => write(o)} />)}</View>
      ) : (
        <Words label={label} value={words(name)} hint={s.hint} onCommit={(text) => (s.is === "number" ? attempt(() => setSettingText(name, text)) : write(text))} />
      )}
    </Labelled>
  );
}

/** One line of text with a hint. Enter or leaving it writes it. */
function Words(props: { label: string; value: string; hint: string; onCommit: (value: string) => void }) {
  const draft = linkedSignal(() => props.value);
  const leave = () => draft().trim() !== props.value && props.onCommit(draft().trim());
  return <Input autoCorrect={false} autoCapitalize="none" class={`h-7 flex-1 px-2 ${FIELD}`} accessibilityLabel={props.label} placeholder={props.hint} value={draft()} onChange={({ value }) => draft.set(value)} onSubmit={leave} onBlur={leave} />;
}

/** The key of a web address: a name from the list, or a new one. */
function KeyMenu(props: { path: string; of: string }) {
  const name = `${untracked(() => props.path)}.key`;
  const adding = signal(false);
  const pick = (key: string) => attempt(() => (key ? setSetting(name, key) : putBack(name)));
  return (
    <Labelled label="Key">
      {adding() ? (
        <View class="flex-1 flex-row items-center gap-2">
          <NewKey label={`key of ${props.of}`} onDone={(key) => (pick(key), adding.set(false))} />
          <Button label="Leave it" hint="Leave the new key" onPress={() => adding.set(false)} />
        </View>
      ) : (
        <Menu
          popupClass={POPUP}
          align="start"
          offset={4}
          trigger={
            <View role="button" accessibilityLabel={`Key of ${props.of}`} accessibilityValue={{ text: words(name) || "none" }} class={`h-7 pl-2.5 pr-1.5 flex-row items-center gap-1 rounded-md bg-muted hover:bg-accent ${RING}`}>
              <Text class="text-sm text-foreground">{words(name) || "None"}</Text>
              <Icon name="down" size={14} />
            </View>
          }
        >
          {keys().map((k) => <Item label={plain(k)} onSelect={() => pick(plain(k))} />)}
          <Item label="None" onSelect={() => pick("")} />
          <Item label="New key…" onSelect={() => adding.set(true)} />
        </Menu>
      )}
    </Labelled>
  );
}

// ---- trying it ----

/** Whether it was said that a try is a real request. Once is enough, for as long as the window is open. */
const warned = signal(false);
const PICTURE = /\.(png|jpg|webp|gif)$/;
const SOUND = /\.(wav|mp3|ogg|flac)$/;

function Try(props: { slot: string; name: string }) {
  const [slot, name] = untracked(() => [props.slot, props.name]);
  const now = signal<"" | "sure" | "asking">("");
  const came = signal<Tried | null>(null);
  const copied = signal(false);
  let round = 0;
  const ask = async () => {
    const mine = ++round;
    batch(() => (warned.set(true), now.set("asking"), came.set(null)));
    const all = await tryModel(slot, name).catch((e): Tried => ({ files: [], error: String(e), answer: null }));
    // It was stopped meanwhile.
    if (mine !== round) return;
    batch(() => (now.set(""), came.set(all)));
    const sound = all.files.find((f) => SOUND.test(f));
    if (sound) attempt(() => playFile(sound));
  };
  const stop = () => (round++, stopTry(), now.set(""));
  const copy = async () => {
    await Clipboard.writeText(came()!.answer!);
    copied.set(true);
    setTimeout(() => copied.set(false), 1500);
  };
  return (
    <View class="gap-2">
      <View class="flex-row items-center gap-2">
        {now() === "sure" ? (
          <View class="flex-1 flex-row items-center gap-2">
            <Text class="flex-1 min-w-0 text-sm text-foreground">This asks the service for one small thing, and may cost something.</Text>
            <Button label="Ask it" main hint={`Ask ${name}`} onPress={() => void ask()} />
            <Button label="Leave it" hint={`Do not ask ${name}`} onPress={() => now.set("")} />
          </View>
        ) : now() === "asking" ? (
          <View class="flex-row items-center gap-3"><Text class="text-sm text-muted-foreground">Asking. This can take a while.</Text><Button label="Stop" hint={`Stop asking ${name}`} onPress={stop} /></View>
        ) : (
          <Button label="Try it" hint={`Try ${name}`} onPress={() => (warned() ? void ask() : now.set("sure"))} />
        )}
      </View>
      {came()?.error ? (
        <View role="alert" accessibilityLabel={came()!.error!} class="pl-3 pr-2 py-1.5 flex-row items-center gap-3 rounded-md bg-input">
          <Icon name="warn" size={14} class="tint-primary" />
          <Text class="flex-1 min-w-0 text-sm text-foreground">{came()!.error!}</Text>
          {came()!.answer ? <Button label={copied() ? "Copied" : "Copy the answer"} onPress={() => void copy()} /> : null}
        </View>
      ) : null}
      {(came()?.files ?? []).map((f) => (
        <View class="flex-row items-end gap-3">
          {PICTURE.test(f) ? <Image testID="tried" class="h-40 w-40 rounded-md bg-input" style={{ objectFit: "contain" }} accessibilityLabel={`What ${name} made`} src={`file://${f.split("/").map(encodeURIComponent).join("/")}`} /> : null}
          {SOUND.test(f) ? <Button label="Play it" onPress={() => attempt(() => playFile(f))} /> : null}
          {PICTURE.test(f) || SOUND.test(f) ? null : <Text class="text-sm text-foreground">It works. A video came.</Text>}
          <Button label="Open" hint={`Open what ${name} made`} onPress={() => void openPath(f).catch(() => tell("No app on this computer opens it."))} />
          <Button label="Show in file manager" onPress={() => reveal(f)} />
        </View>
      ))}
    </View>
  );
}

// ---- a slot ----

/** The entries that are open, by their names. */
const unfolded = signal<Record<string, true>>({});
const turn = (all: Record<string, true>, key: string): Record<string, true> => {
  const { [key]: was, ...rest } = all;
  return was ? rest : { ...rest, [key]: true };
};

/** A line of the engine that is no mistake. */
const Note = (props: { of: Mistake }) => <Text class="pl-6 py-0.5 text-xs text-muted-foreground">{wordsOf(props.of)}</Text>;

function EntryRow(props: { slot: string; name: string }) {
  const [slot, name] = untracked(() => [props.slot, props.name]);
  const path = `models.${slot}.${quoted(name)}`;
  const use = `models.${slot}.use`;
  const entry = computed((): Model | undefined => models().find((s) => s.slot === slot)?.entries.find((e) => e.name === name), { equals: same });
  const how = computed(() => entry()?.how ?? null);
  const good = computed(() => !!entry()?.good);
  const texts = () => entry()?.texts ?? {};
  const open = computed(() => !!unfolded()[path]);
  const more = signal(false);
  const naming = signal(false);
  const usual = computed(() => (got(use) as Got).value === name);
  const off = computed(() => isBroken(MODELS, false));
  const first = computed(() => (how() ? words(`${path}.${how()}`) || texts().run || "" : ""));
  return (
    <View testID={path} class="rounded-md" classList={{ "opacity-50": off() }} style={{ pointerEvents: off() ? "none" : "auto" }}>
      <View class="min-h-10 pl-6 pr-1 flex-row items-center gap-2">
        <View role="radio" accessibilityLabel={`Use ${name} for ${slot}`} accessibilityState={{ checked: usual(), disabled: !good() }} onPress={() => good() && attempt(() => setSetting(use, name))} class={`size-5 items-center justify-center rounded-full ${RING}`}>
          <View class="size-3.5 items-center justify-center rounded-full border border-muted-foreground" classList={{ "border-primary": usual() }}>{usual() ? <View class="size-1.5 rounded-full bg-primary" /> : null}</View>
        </View>
        {naming() ? (
          <View class="flex-1 flex-row"><Field label={`New name for ${name}`} value={name} autoFocus onCommit={(to) => to && attempt(() => renameAll(path, to))} onLeave={() => naming.set(false)} /></View>
        ) : (
          <View role="button" accessibilityLabel={`${name} for ${slot}`} accessibilityState={{ expanded: open() }} onPress={() => unfolded.update((u) => turn(u, path))} class={`flex-1 min-w-0 min-h-8 px-1 flex-row items-center gap-2 rounded-md hover:bg-muted ${RING}`}>
            <Icon name={open() ? "down" : "right"} size={14} />
            <Text class="text-sm text-foreground">{name}</Text>
            <Text class="flex-1 min-w-0 text-xs text-muted-foreground truncate">{`${how() ? KIND[how()!] : "Not finished"}${first() ? `, ${first()}` : ""}`}</Text>
          </View>
        )}
        <Button label="Rename" hint={`Rename ${name}`} onPress={() => naming.set(true)} />
        <Button label="Remove" hint={`Remove ${name}`} onPress={() => attempt(() => removeAll(path))} />
      </View>
      {open() ? (
        <View class="ml-[52px] mr-1 mb-3 gap-1">
          {how() ? FIELDS[how()!][0].map((s) => <EntryField path={path} of={name} shape={s} texts={texts()} />) : null}
          {how() === "url" ? <KeyMenu path={path} of={name} /> : null}
          {how() === "url" ? (
            <View role="button" accessibilityLabel={`How ${name} is asked`} accessibilityState={{ expanded: more() }} onPress={() => more.update((m) => !m)} class={`h-7 self-start pr-2 flex-row items-center gap-1 rounded-md hover:bg-muted ${RING}`}>
              <Icon name={more() ? "down" : "right"} size={14} />
              <Text class="text-sm text-muted-foreground">How to send, where the result is, and later</Text>
            </View>
          ) : null}
          {how() && more() ? FIELDS[how()!][1].map((s) => <EntryField path={path} of={name} shape={s} texts={texts()} />) : null}
          {how() === "url" && good() ? <View class="pt-1"><Try slot={slot} name={name} /></View> : null}
          {how() !== "url" && good() ? <Dim>Checked: the file is there.</Dim> : null}
        </View>
      ) : null}
    </View>
  );
}

/** What is to be filled in for a new entry of each kind. */
const ASKS = { url: [["url", "https://"]], comfy: [["comfy", "http://127.0.0.1:8188"], ["workflow", "the workflow's file"]], run: [["run", "the program's path"]] } as const;

function Adding(props: { slot: string; how: keyof typeof ASKS; onDone: () => void }) {
  const [slot, how] = untracked(() => [props.slot, props.how]);
  const typed = signal<Record<string, string>>({});
  const inputs: InputRef[] = [];
  const add = () => {
    const name = (typed().name ?? "").trim();
    const empty = ASKS[how].find(([f]) => !(typed()[f] ?? "").trim());
    if (!name || name.includes('"') || name === "use") return tell("Give it a name first, without quotes. The name use is taken.");
    if (models().find((s) => s.slot === slot)?.entries.some((e) => e.name === name)) return tell(`There is already one called ${name}. Pick another name.`);
    if (empty) return tell(`Fill in ${empty[1]}.`);
    const path = `models.${slot}.${quoted(name)}`;
    attempt(() => {
      batch(() => {
        for (const [f] of ASKS[how]) setSetting(`${path}.${f}`, typed()[f].trim());
      });
      unfolded.update((u) => ({ ...u, [path]: true }));
      props.onDone();
    });
  };
  const input = (field: string, label: string, hint: string, wide: string, at: number) => (
    <Input
      ref={(r: InputRef) => (inputs[at] = r)}
      autoFocus={at === 0}
      autoCorrect={false}
      autoCapitalize="none"
      class={`h-7 px-2 ${wide} ${FIELD}`}
      accessibilityLabel={label}
      placeholder={hint}
      value={typed()[field] ?? ""}
      onChange={({ value }) => typed.update((t) => ({ ...t, [field]: value }))}
      onSubmit={() => (inputs[at + 1] ? inputs[at + 1].focus() : add())}
    />
  );
  return (
    <View class="ml-6 mr-1 my-1 flex-row flex-wrap items-center gap-2">
      <Text class="text-sm text-muted-foreground">{KIND[how]}</Text>
      {input("name", "Name of the new one", "A name", "w-[120px]", 0)}
      {ASKS[how].map(([f, hint], i) => input(f, aboutOf(f), hint, "flex-1 min-w-[150px]", i + 1))}
      <Button label="Add" hint="Add it" main onPress={add} />
      <Button label="Leave it" hint="Add nothing" onPress={props.onDone} />
    </View>
  );
}

function SlotPart(props: { slot: string }) {
  const slot = untracked(() => props.slot);
  const use = `models.${slot}.use`;
  const adding = signal<keyof typeof ASKS | null>(null);
  const names = computed(() => models().find((s) => s.slot === slot)?.entries.map((e) => e.name) ?? [], { equals: same });
  const isMine = (m: Mistake) => !!m.name && `${m.name}.`.startsWith(`models.${slot}.`);
  const wrongs = computed(() => wrong().filter(isMine), { equals: same });
  const remarks = computed(() => notes().filter(isMine), { equals: same });
  const about = () => (list().settings.find((e) => e.name === use)?.about ?? slot).split(":")[0];
  const project = computed(() => (got(use)?.from === "project" ? String(got(use)!.value) : ""));
  return (
    <View testID={`models.${slot}`} class="pb-2">
      <View class="min-h-9 pl-6 pr-1 flex-row items-center gap-2">
        <Text class="text-sm font-semibold text-foreground">{about()}</Text>
        <View class="flex-1 min-w-0"><Dim>{project() ? `This project uses ${project()}` : names().length ? "" : "Nothing yet"}</Dim></View>
        <Menu
          popupClass={POPUP}
          align="end"
          offset={4}
          trigger={<View role="button" accessibilityLabel={`Add for ${slot}`} class={`h-7 px-2.5 justify-center rounded-md bg-muted hover:bg-accent ${RING}`}><Text class="text-sm text-foreground">Add</Text></View>}
        >
          {(["url", "comfy", "run"] as const).map((h) => <Item label={KIND[h]} off={isBroken(MODELS, false)} onSelect={() => adding.set(h)} />)}
        </Menu>
      </View>
      {wrongs().length ? <View class="pl-6"><Mistakes of={wrongs()} /></View> : null}
      {remarks().map((m) => <Note of={m} />)}
      <Each of={names()}>{(n) => <EntryRow slot={slot} name={n()} />}</Each>
      {adding() ? <Adding slot={slot} how={adding()!} onDone={() => adding.set(null)} /> : null}
    </View>
  );
}

/** The slots with these words in their name, sentence or entries. */
export const slotsWith = (find: (...texts: string[]) => boolean) =>
  models().filter((s) => find(`models.${s.slot}`, list().settings.find((e) => e.name === `models.${s.slot}.use`)?.about ?? "", ...s.entries.map((e) => e.name))).map((s) => s.slot);

export function Models(props: { find: (...texts: string[]) => boolean }) {
  const found = computed(() => slotsWith(props.find), { equals: same });
  return (
    <View>
      <Text class="pl-6 pb-2 text-sm text-muted-foreground">Agents use these to make things. A project only says a name, and never an address or a key.</Text>
      <Each of={found()}>{(s) => <SlotPart slot={s()} />}</Each>
    </View>
  );
}
