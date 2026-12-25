import whole, { "module.exports" as me, k } from './m.cjs';
export function probe() {
  return `${me === whole} ${me.k} ${k}`;
}
