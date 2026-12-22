const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
async function f(a, b = 2, ...rest) { await null; return [a, b, rest]; }
f(1).then((v) => log('one', v));
f(1, 5, 6, 7).then((v) => log('many', v));
log('length', f.length);
log('sync end');
