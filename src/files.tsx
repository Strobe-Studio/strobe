// The project's files, grouped by what they are for.
import { Scroll, signal, Text, View } from "nsh";
import { Input } from "nsh/base";
import { add, doc, openDoc, openScene, pickProject, project, scene, type FileEntry } from "./studio";
import { Button, Heading } from "./ui";

const label = (f: FileEntry) => f.path.replace(/^(docs|scenes)\//, "").replace(/(\.scene\.json|\.md)$/, "");

function Row(props: { file: FileEntry }) {
  const on = () => (props.file.kind === "scene" ? scene()?.path : doc()?.path) === props.file.path;
  return (
    <View
      onPress={() => (props.file.kind === "scene" ? openScene(props.file.path) : openDoc(props.file.path))}
      role="button"
      accessibilityLabel={`Open ${label(props.file)}`}
      class="h-8 px-2 justify-center rounded-md hover:bg-muted"
      classList={{ "bg-muted": on() }}
    >
      <Text class="text-sm text-foreground">{label(props.file)}</Text>
    </View>
  );
}

function Group(props: { title: string; kind: FileEntry["kind"]; add?: "doc" | "scene" }) {
  const naming = signal(false);
  const name = signal("");
  const files = () => project()?.files.filter((f) => f.kind === props.kind) ?? [];
  const done = () => {
    if (props.add && name().trim() && add(props.add, name())) {
      naming.set(false);
      name.set("");
    }
  };
  return (
    <View class="gap-1">
      <View class="h-8 pl-2 flex-row items-center justify-between">
        <Heading text={props.title} />
        {props.add ? <Button label={naming() ? "Cancel" : "New"} hint={`New ${props.add === "doc" ? "document" : "scene"}`} onPress={() => naming.update((n) => !n)} /> : null}
      </View>
      {naming() ? (
        <View class="h-8 mb-1 px-2 flex-row items-center rounded-md border border-border">
          <Input
            autoFocus
            testID="new-name"
            class="flex-1 text-sm text-foreground"
            accessibilityLabel={`Name of the new ${props.add === "doc" ? "document" : "scene"}`}
            placeholder="Name, then Enter"
            value={name()}
            onChange={({ value }) => name.set(value)}
            onSubmit={done}
          />
        </View>
      ) : null}
      {files().map((f) => <Row file={f} />)}
    </View>
  );
}

export function Files() {
  return (
    <View class="w-[230px] border-r border-border">
      <Scroll class="flex-1" contentClass="p-3 gap-4">
        <Group title="Documents" kind="doc" add="doc" />
        <Group title="Scenes" kind="scene" add="scene" />
        {project()?.files.some((f) => f.kind === "text") ? <Group title="Other files" kind="text" /> : null}
      </Scroll>
      <View class="p-2 flex-row gap-1 border-t border-border">
        <Button label="Open project" onPress={() => void pickProject(false)} />
        <Button label="New project" onPress={() => void pickProject(true)} />
      </View>
    </View>
  );
}
