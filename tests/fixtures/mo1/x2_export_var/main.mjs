import { v, bump } from './m.mjs';
export function probe() { const a = v; bump(); return a + "," + v; }
