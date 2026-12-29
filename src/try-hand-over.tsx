// The plate of src/hand-over.tsx alone, for Point.test.tsx only, until a page of Strobe uses it. The test says where the
// state folder is, as the app's storage "state", and what the person's settings are, as "settings".
import { mount, Storage, View } from "nsh";
import { Window } from "nsh/desktop";
import { Studio } from "strobe-native";
import { HandOver } from "./hand-over";
import { lookAtSettings } from "./settings";
import { start } from "./tabs";
import { useTheme } from "./theme";

const TEXT = "In /home/me/my-film, run `strobe job boards/story.board.yaml next` and do what it says. Go on until it says that it waits or is done.";
useTheme();
mount(() => <Window id="main" title="The plate">{() => <View class="flex-1 p-6 bg-background"><HandOver text={TEXT} /></View>}</Window>);
void start().then(async () => {
  const settings = await Storage.getItem("settings");
  if (settings) Studio.testWrite("config/preferences.yaml", settings);
  lookAtSettings();
  setTimeout(() => void Storage.setItem("ready", "yes"), 400);
});
