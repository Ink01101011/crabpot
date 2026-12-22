const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const j = (v) => JSON.stringify(v);
export function probe() {
  const n = Object.create(null); n.a = 1;
  const m = Object.create(null); m.toString = () => 'own'; m.valueOf = () => 42;
  return [t(() => n.toString()), t(() => n.valueOf()), t(() => n.hasOwnProperty('a')), t(() => n.toLocaleString()),
    t(() => n.propertyIsEnumerable('a')), t(() => m.toString()), t(() => m.valueOf()), t(() => String(m)), t(() => m + 1), t(() => n.missing())].join('|');
}
