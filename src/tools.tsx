// The drawing tools, left of the stage.
import { View } from "nsh";
import { keyOf } from "./commands";
import type { IconName } from "./icons";
import { run, scene, type Tool } from "./studio";
import { IconButton } from "./ui";

export const TOOLS: { id: Tool; label: string; key: string; icon: IconName }[] = [
  { id: "select", label: "Move", key: "v", icon: "select" },
  { id: "rect", label: "Rectangle", key: "r", icon: "rect" },
  { id: "ellipse", label: "Ellipse", key: "o", icon: "ellipse" },
  { id: "line", label: "Line", key: "l", icon: "line" },
  { id: "pencil", label: "Pencil", key: "n", icon: "pencil" },
];

export function Tools() {
  return (
    <View role="toolbar" accessibilityLabel="Tools" class="w-11 py-2 items-center gap-1 bg-background">
      {TOOLS.map((t) => (
        <IconButton icon={t.icon} label={t.label} keys={keyOf(t.id)} side="right" strong on={scene()?.tool === t.id} onPress={() => run({ do: "tool", tool: t.id })} />
      ))}
    </View>
  );
}
