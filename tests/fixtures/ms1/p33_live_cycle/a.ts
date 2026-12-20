import { bump } from "./main.ts";
export let hits = 0;
export function hit(): number {
  hits += 1;
  return bump();
}
