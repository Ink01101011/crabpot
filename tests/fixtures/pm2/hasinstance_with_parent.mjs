class P extends Error { }
function mk(name, parent) {
  function _() {}
  Object.defineProperty(_, Symbol.hasInstance, { value: (inst) => { if (parent && inst instanceof parent) return true; return !!(inst && inst.tags && inst.tags.includes(name)); } });
  return _;
}
export function probe() { const T = mk('t', P); return [new P() instanceof T, ({ tags: ['t'] }) instanceof T, ({ tags: [] }) instanceof T, 1 instanceof T].join('|'); }
