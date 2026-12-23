function mkCtor(name, initializer) {
  function init(inst, def) {
    if (!inst._z) { Object.defineProperty(inst, '_z', { value: { def, traits: new Set() }, enumerable: false }); }
    inst._z.traits.add(name);
    initializer(inst, def);
  }
  function _(def) { const inst = this; init(inst, def); return inst; }
  Object.defineProperty(_, 'init', { value: init });
  Object.defineProperty(_, Symbol.hasInstance, { value: (inst) => inst?._z?.traits?.has(name) });
  Object.defineProperty(_, 'name', { value: name });
  return _;
}
const Base = mkCtor('Base', (inst, def) => { inst.kind = def.kind; });
const Str = mkCtor('Str', (inst, def) => { Base.init(inst, def); inst.min = def.min ?? 0; });
const Num = mkCtor('Num', (inst, def) => { Base.init(inst, def); });
export function probe() {
  const s = new Str({ kind: 'string', min: 2 });
  const n = new Num({ kind: 'number' });
  return [s.kind, s.min, s instanceof Str, s instanceof Base, s instanceof Num, n instanceof Base, Str.name, JSON.stringify(Object.keys(s)), JSON.stringify(s), [...s._z.traits].join(',')].join('|');
}
