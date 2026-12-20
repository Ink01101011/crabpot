import * as types from "./types.ts";
import * as barrel from "./barrel.ts";
import * as star from "./star.ts";
import * as mixed from "./mixed.ts";
import * as commented from "./commented.ts";
import { type Shape, area } from "./types.ts";

const shape: Shape = { sides: 3 };
const keys = (ns: object) => Object.keys(ns).sort();
console.log(JSON.stringify({
  types: Object.keys(types),
  barrel: Object.keys(barrel),
  star: keys(star),
  mixed: keys(mixed),
  commented: keys(commented),
  area: area(shape),
}));
