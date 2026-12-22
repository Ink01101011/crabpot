import { f } from './a.mjs';
function attempt(g) { try { return String(g()); } catch (e) { return e.name + ": " + e.message; } }
export const fromB = attempt(() => f(1)) + "/" + attempt(() => f());
