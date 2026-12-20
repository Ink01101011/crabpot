import {
  type Shape, // a type: no runtime binding
  /* a value */ area,
  unit,
} from "./types.ts";

export const c = area({ sides: 1 } as Shape) + unit;
