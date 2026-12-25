class Named { toString(n) { return 'named' + n; } }
const id = (x) => x;
const said = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const made = (p) => Object.create(p);
export function probe() {
  const out = [];
  const none = Object.create(null);
  const all = [made({ a: 1 }), made(made({ b: 2 })), made({ toString() { return 42; } }), made({ toString: (...a) => a }), { toString() { return this.k; }, k: null }];
  all.push(made(none), none, new Named(), 255, 'text', [1, [2, 3]], true, { a: 1 });
  for (const o of all) out.push(said(() => id(o).toString()));
  for (const o of [all[2], all[3], all[4], all[7], 255, 'text']) out.push(said(() => o.toString(16)));
  const [first] = all;
  first.toString = () => 'own';
  out.push(first.toString(), all[1].toString() === '[object Object]');
  return JSON.stringify(out);
}
