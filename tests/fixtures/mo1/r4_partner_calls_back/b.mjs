import { useBump } from './a.mjs';
export function bump(i) { return i + 1; }
export const fromB = useBump(1);
