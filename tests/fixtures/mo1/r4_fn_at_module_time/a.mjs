import { bv, bump } from './b.mjs';
export const av = 1;
function peek() { try { return bv; } catch (e) { return -1; } }
export const seen = peek();
export function loop(n) { let s = 0; for (let i = 0; i < n; i++) { s += bv; } return s; }
export function calls(n) { let s = 0; for (let i = 0; i < n; i++) { s += bump(i); } return s; }
