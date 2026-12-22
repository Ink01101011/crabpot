const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
const ps = [];
for (const name of ['a', 'b', 'c']) {
  const tag = name.toUpperCase();
  ps.push(Promise.resolve(name).then((v) => tag + v));
}
Promise.all(ps).then((v) => log('loop', v));
const out = [];
for (const n of [1, 2, 3]) {
  Promise.resolve(n * 10).then((v) => { out.push(n + v); if (out.length === 3) log('pushed', out); });
}
log('sync end');
