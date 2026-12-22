const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
class Lazy {
  constructor(v) { this.v = v; }
  then(res, rej) { log('Lazy.then', this.v); res(this.v * 2); }
}
async function f() {
  const a = await new Lazy(3);
  log('awaited', a);
  return new Lazy(10);
}
f().then((v) => log('returned thenable adopted', v));
log('sync end');
