const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const o = Object.create(null);
  o.a = 1;
  return [t(() => String(o)), t(() => o + ''), t(() => `${o}`), o.__proto__ === undefined, Object.hasOwn(o, 'a'), t(() => o.constructor.name)].join('|');
}
