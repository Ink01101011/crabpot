import { inc, incLog } from './a.mjs';
function attempt(f) { try { return String(f()); } catch (e) { return e.name + ': ' + e.message; } }
export const fromB = attempt(inc) + '/' + attempt(incLog);
