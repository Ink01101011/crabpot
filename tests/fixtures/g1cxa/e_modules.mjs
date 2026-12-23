import dflt, { named, listed, other, live, make, keep, box } from './lib.mjs';
function getNative(o, k) { return o[k]; }
const dp = getNative(Object, 'defineProperty');
function hide(p) { dp(p, 'h', { value: 1, enumerable: false }); return [Object.keys(p), p.h]; }
export function probe() {
  return JSON.stringify([hide(named), hide(listed), hide(other), hide(dflt), hide(live), hide(make()), keep(), hide(box.inner), hide(box)]);
}
