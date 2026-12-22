const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
async function job(name, n) {
  for (let i = 0; i < n; i++) { log(name, i); await null; }
  return name + n;
}
Promise.all([job('a', 3), job('b', 2), job('c', 1)]).then((v) => log('all', v));
log('sync end');
