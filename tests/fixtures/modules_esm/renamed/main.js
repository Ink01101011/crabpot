// J105-MA1 (C02): renamed exports (`export { a as b }`, `export { a as default }`) and renamed
// imports (`import { b as c }`).
import plus, { add as addUp, pi } from './math.js';

export function probe() {
  return JSON.stringify([addUp(1, 2), plus(3, 4), pi]);
}
