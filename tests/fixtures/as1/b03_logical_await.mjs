const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
async function val(x) { await null; log('val', x); return x; }
async function f(a) {
  const x = a && await val('right-and');
  const y = a || await val('right-or');
  const z = a ?? await val('right-nullish');
  return [x, y, z];
}
f(0).then((v) => log('f(0)', v));
f(1).then((v) => log('f(1)', v));
f(null).then((v) => log('f(null)', v));
log('sync end');
