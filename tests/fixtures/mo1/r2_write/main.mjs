import { ns } from './barrel.mjs';
export function probe() { try { ns.a = 5; return "no"; } catch (e) { return e.name + ": " + e.message; } }
