// A soldier clip. The map's objects say which side each one is on in their data; this reads it in start(), so
// the scene can set the battle up from the clips. The rules and the enemy know no clip, so this is the only place
// that turns a clip into something the rules understand.

import { Clip } from "strobe";
import type { Side } from "../logic/rules";

export default class Soldier extends Clip<"Soldier"> {
  /** Which side it is on, as the map's object said. */
  side: Side = "ally";

  start(data?: { side?: Side }) {
    this.side = data?.side === "enemy" ? "enemy" : "ally";
  }
}