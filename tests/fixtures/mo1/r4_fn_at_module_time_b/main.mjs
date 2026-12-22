import { useA } from './b.mjs';
import { seen } from './a.mjs';
export function probe() { let r; try { r = String(useA()); } catch (e) { r = e.name + ': ' + e.message; } return String(seen) + '|' + r; }
