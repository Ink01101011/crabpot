import type { Name } from "./types.ts";
import { Shape, area } from "./types.ts";

export const label: Name = "mixed";
export const total = area({ sides: 2 } as Shape);
export { Shape, area as areaOf };
