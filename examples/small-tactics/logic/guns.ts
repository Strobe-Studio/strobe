// The guns, read from data/guns.csv. The scene and the tests both need them, and neither should read the table
// itself, so this is the one place that turns the table into the shape the rules use.

import { table } from "strobe";
import type { Guns } from "./rules.ts";

/** Every gun of data/guns.csv, by its name, as the rules take it. */
export function guns(): Guns {
  const out: Guns = {};
  for (const row of table("guns")) {
    out[row.name] = { range: Number(row.range), damage: Number(row.damage), chance: Number(row.chance), shots: Number(row.shots) };
  }
  return out;
}