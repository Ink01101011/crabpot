import { bump } from './b.mjs';
export function useBump(i) { return bump(i); }
export const fromA = useBump(10);
