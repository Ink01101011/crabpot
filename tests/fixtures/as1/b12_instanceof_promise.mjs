const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
async function f() { return 1; }
const th = { then() {} };
log('async result', f() instanceof Promise);
log('resolve', Promise.resolve(1) instanceof Promise);
log('then result', Promise.resolve(1).then(() => 2) instanceof Promise);
log('thenable', th instanceof Promise);
log('number', 5 instanceof Promise);
log('null', null instanceof Promise);
log('all', Promise.all([]) instanceof Promise);
log('new', new Promise(() => {}) instanceof Promise);
