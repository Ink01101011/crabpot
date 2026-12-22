const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
async function outer(n) {
  async function inner(m) { await null; log('inner', m); return m * n; }
  const a = await inner(1);
  const b = await inner(2);
  return a + b;
}
outer(10).then((v) => log('outer', v));
outer(100).then((v) => log('outer', v));
log('sync end');
