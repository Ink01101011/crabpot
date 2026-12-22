import { setX, setBoth } from './a.mjs';
function attempt(f) { try { return String(f()); } catch (e) { return e.name + ": " + e.message; } }
let n = 0;
function side() { n += 1; return 5; }
export const fromB = attempt(() => setX(side())) + "/" + n + "/" + attempt(() => setBoth(7));
