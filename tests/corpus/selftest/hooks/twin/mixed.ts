import type { Name } from "./types.ts";
import { type Shape, area } from "./types.ts";

export const label: Name = "mixed";
export const total = area({ sides: 2 } as Shape);
export { type Shape, area as areaOf };
