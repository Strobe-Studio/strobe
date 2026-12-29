// The project's folders and files.
import { Clipboard, computed, Text, View, type ViewRef } from "nsh";
import { ContextMenu, Menu, Tree, type TreeItem } from "nsh/base";
import { openPath, revealPath } from "nsh/desktop";
import { keyOf } from "./commands";
import { CopyItem } from "./hand-over";
import { Icon } from "./icons";
import { noteOnFile } from "./notes.ts";
import { alsoFile, choose, chosenFiles, openAgent } from "./point";
import { focusStage } from "./stage";
import { infoOf, isDrawing, project, tell } from "./studio";
import { chosen, close, folders, kindOf, nameOf, naming, open, openToSide, panes, pickProject, remember } from "./tabs";
import { Item, POPUP, RING } from "./ui";

export const copyPath = (path: string) => void Clipboard.writeText(infoOf(path)?.full ?? path);
export const openOutside = (path: string) => {
  const info = infoOf(path);
  if (info) openPath(info.full).catch(() => tell(`No app on this computer opens ${nameOf(path)}.`));
};

export const reveal = (full: string) => void revealPath(full).catch((e) => tell(`The file manager could not show it: ${e instanceof Error ? e.message : e}`));

type Folder = { folders: Map<string, Folder>; files: string[] };
/** The folders, worked out from the paths. Folders come before files. */
const tree = computed(() => {
  const top: Folder = { folders: new Map(), files: [] };
  for (const f of project()?.files ?? []) {
    let at = top;
    for (const name of f.path.split("/").slice(0, -1)) {
      if (!at.folders.has(name)) at.folders.set(name, { folders: new Map(), files: [] });
      at = at.folders.get(name)!;
    }
    at.files.push(f.path);
  }
  const all: string[] = [];
  const items = (f: Folder, path: string): TreeItem[] => [
    ...[...f.folders].map(([name, inside]) => {
      const id = `${path}${name}/`;
      all.push(id);
      return { id, label: name, children: items(inside, id) };
    }),
    ...f.files.map((p) => ({ id: p, label: nameOf(p) })),
  ];
  return { items: items(top, ""), all };
});
/** Very full folders start closed: they are mostly pictures that a scene is made of. */
const MANY = 40;
const isOpen = (item: TreeItem) => folders()[item.id] ?? (item.children?.length ?? 0) <= MANY;
const opened = computed(() => {
  const ids: string[] = [];
  const walk = (items: TreeItem[]) => {
    for (const i of items) {
      if (!i.children) continue;
      if (isOpen(i)) ids.push(i.id);
      walk(i.children);
    }
  };
  walk(tree().items);
  return ids;
});
const setOpened = (expanded: string[]) => {
  const next = { ...folders() };
  for (const id of tree().all) if (expanded.includes(id) !== opened().includes(id)) next[id] = expanded.includes(id);
  folders.set(next);
  remember();
};

/** The press that is on its way through the tree has Ctrl or Cmd held: it takes one more file. */
let adding = false;

/** A folder has a chevron before its icon. What is in it lines up under its name. */
function Row(props: { id: string; label: string; folder: boolean; depth: number }) {
  let row: ViewRef | undefined;
  const where = async () => {
    const m = await row?.measure();
    return m ? { ...m.pagePosition, ...m.bounds.size } : null;
  };
  const kind = () => (props.folder ? "folder" : kindOf(props.id));
  /** This one, or all that are chosen when it is one of them. */
  const mean = () => !chosenFiles().includes(props.id) && choose({ is: "files", paths: [props.id] });
  return (
    <ContextMenu
      popupClass={POPUP}
      class="flex-1"
      trigger={
        <View
          ref={(r: ViewRef) => (row = r)}
          class="h-[26px] pr-2 flex-row items-center gap-1.5 rounded-md"
          classList={{ "bg-accent": chosenFiles().length > 1 && chosenFiles().includes(props.id) }}
          style={{ paddingLeft: 2 + props.depth * 21 }}
          onTouchStartCapture={(e) => (adding = e.modifiers.control || e.modifiers.platform)}
        >
          <View class="w-3.5 -mr-1">{props.folder ? <Icon name={opened().includes(props.id) ? "down" : "right"} size={14} /> : null}</View>
          <Icon name={kind()} size={15} />
          <Text class="flex-1 min-w-0 text-sm truncate" classList={{ "text-muted-foreground": props.folder, "text-foreground": !props.folder }}>{props.label}</Text>
        </View>
      }
    >
      {props.folder ? (
        <View>
          {props.id === "docs/" || props.id === "scenes/" ? <Item label={props.id === "docs/" ? "New document" : "New scene"} onSelect={() => naming.set(props.id === "docs/" ? "doc" : "scene")} /> : null}
          <CopyItem first={mean} />
        </View>
      ) : (
        <View>
          <Item label="Open" onSelect={() => open(props.id)} />
          <Item label="Open to the side" onSelect={() => openToSide(props.id)} />
          <Item label="Open in another app" onSelect={() => openOutside(props.id)} />
          <Item label="Copy path" onSelect={() => copyPath(props.id)} />
          <Item label="Note" onSelect={() => noteOnFile(props.id, where)} />
          <CopyItem first={mean} />
          <Item label="Close tab" off={!panes().some((p) => p.tabs.includes(props.id))} onSelect={() => close(props.id)} />
        </View>
      )}
    </ContextMenu>
  );
}

export function Files() {
  const show = (id: string) => {
    if (id.endsWith("/")) return;
    open(id);
    if (isDrawing(kindOf(id))) focusStage();
  };
  return (
    <View class="flex-1 min-h-0">
      <View class="h-9 pl-1.5 pr-1.5 flex-row items-center">
        <View class="flex-1 min-w-0 flex-row">
          <Menu
            popupClass={POPUP}
            align="start"
            offset={4}
            trigger={
              <View role="button" accessibilityLabel="Project" class={`h-7 max-w-[210px] px-2 flex-row items-center gap-1 rounded-md hover:bg-muted aria-expanded:bg-muted ${RING}`}>
                <Text class="min-w-0 shrink text-sm font-semibold text-foreground truncate">{project()?.name ?? ""}</Text>
                <Icon name="down" size={14} />
              </View>
            }
          >
            <Item label="Open project" keys={keyOf("open-project")} onSelect={() => void pickProject(false)} />
            <Item label="New project" onSelect={() => void pickProject(true)} />
            <Item label="Show in file manager" onSelect={() => project() && reveal(project()!.root)} />
            <Item label="Open my agent" onSelect={openAgent} />
          </Menu>
        </View>
        <Menu popupClass={POPUP} align="end" offset={4} trigger={<View class={`h-7 w-7 items-center justify-center rounded-md hover:bg-muted aria-expanded:bg-muted ${RING}`} role="button" accessibilityLabel="New file"><Icon name="plus" size={16} /></View>}>
          <Item label="New document" onSelect={() => naming.set("doc")} />
          <Item label="New scene" onSelect={() => naming.set("scene")} />
        </Menu>
      </View>
      <Tree
        class="flex-1"
        listClass="px-1.5 pb-1.5"
        accessibilityLabel="Files"
        items={tree().items}
        expanded={opened()}
        onExpandedChange={({ expanded }) => setOpened(expanded)}
        selected={chosen()}
        onSelectedChange={({ selected }) => {
          chosen.set(selected);
          if (!adding) choose({ is: "files", paths: [selected] });
        }}
        onItemPress={({ id, clicks }) => {
          if (clicks < 2) (adding ? alsoFile : show)(id);
          adding = false;
        }}
        onAction={({ id }) => show(id)}
        itemClass={`rounded-md hover:bg-muted selected:bg-accent selected:hover:bg-accent ${RING}`}
        renderItem={(e) => <Row id={e.id} label={e.label} folder={e.folder} depth={e.depth} />}
        empty={<Text class="p-3 text-sm text-muted-foreground">No files yet. Make a document or a scene.</Text>}
      />
    </View>
  );
}
