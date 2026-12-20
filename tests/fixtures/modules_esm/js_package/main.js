// J105-MA1 (Finding 0): a two-file JavaScript package, untyped; `./lib/util.js` names the
// JavaScript module as Node resolves it.
import { add, label, LIMIT } from './lib/util.js';

export function probe() {
  const out = [];
  out.push(add(2, 3));
  out.push(add('2', 3));
  out.push(label('x'));
  out.push(LIMIT * 2);
  return JSON.stringify(out);
}
