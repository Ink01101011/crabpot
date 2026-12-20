// A single non-NFKC export read through a namespace import, and its keys.
import * as ns from "./lib.ts";
import { ﬁx as alias } from "./lib.ts";
export function probe(): string {
  return JSON.stringify([ns.ﬁx, ns.ｇo(), alias, Object.keys(ns)]);
}
