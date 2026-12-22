class K {}
class E extends Error {}
export function probe() {
  const vs = [undefined, null, 1, 1.5, 's', true, [1], {}, new Date(0), /a/, new Map(), new Set(), function () {}, () => 1, new K(), new Error('e'), new E('x'), 1n, Symbol('q')];
  return vs.map((v) => Object.prototype.toString.call(v)).join(',');
}
