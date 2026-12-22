export * as everything from './m.mjs';
import { everything } from './main.mjs';
export function probe() { return JSON.stringify(everything); }
