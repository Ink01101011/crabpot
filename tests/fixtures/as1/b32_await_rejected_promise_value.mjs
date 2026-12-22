const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
async function f() {
  const p = Promise.reject(new Error('held'));
  try { await p; } catch (e) { log('caught held', e); }
  const q = Promise.resolve('fine');
  log('q', await q);
  return 'done';
}
f().then((v) => log(v));
log('sync end');
