import { getK } from './a.mjs';
function attempt(f) { try { return String(f()); } catch (e) { return e.name + ": " + e.message; } }
export const fromB = attempt(getK);
