import { log, attempt } from './log.mjs';
import { A, af } from './a.mjs';
log.push("b:start");
export class B {}
export function bf() { return "bf"; }
log.push("b:af=" + af());
function readA() { return typeof A; }
export const fromA = attempt(readA);
