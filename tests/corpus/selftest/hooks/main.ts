import * as types from "./types.ts";
import * as barrel from "./barrel.ts";
import * as commented from "./commented.ts";
import { Shape, area } from "./types.ts";

const shape: Shape = { sides: 3 };
console.log(JSON.stringify({ types: Object.keys(types), barrel: Object.keys(barrel), commented: Object.keys(commented), area: area(shape) }));
