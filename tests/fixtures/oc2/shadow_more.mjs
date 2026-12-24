import { Math as M2, Number as N2 } from './own.mjs';
const asParameter = (Math, Object, Map, JSON, process) =>
  [Math.sqrt(4), Object.groupBy([1], 2), Map.groupBy([1], 2), JSON.parse('1', 2), process.nextTick(1)];
function asLocal() {
  const Math = { hypot: (a, b) => a + '~' + b, sin: () => 'sin' };
  const Object = { groupBy: () => 'local group' };
  const JSON = { parse: (a, b) => a + b };
  const process = { nextTick: (f) => f() };
  return [Math.hypot(3, 4), Math.sin(0), Object.groupBy([]), JSON.parse('a', 'b'), process.nextTick(() => 'now')];
}
function asClass() {
  class Map { static groupBy(a) { return `class ${a}`; } }
  return Map.groupBy('m');
}
export function probe() {
  const f = (k) => (...a) => `${k}(${a.length})`;
  const given = asParameter({ sqrt: f('sqrt') }, { groupBy: f('og') }, { groupBy: f('mg') }, { parse: f('parse') }, { nextTick: f('tick') });
  return [...given, ...asLocal(), asClass(), typeof M2, typeof N2, Math.sqrt(4)].join('|');
}
