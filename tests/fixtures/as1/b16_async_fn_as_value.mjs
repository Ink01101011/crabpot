const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
async function double(x) { await null; return x * 2; }
Promise.resolve(4).then(double).then((v) => log('then async fn', v));
const fns = [double];
fns[0](5).then((v) => log('from array', v));
log('name', double.name, 'length', double.length);
const g = double;
g(6).then((v) => log('alias', v));
log('sync end');
