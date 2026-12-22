const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
let res;
const p = new Promise((r) => { res = r; });
res(p);
p.catch((e) => log('self', e));
const q = Promise.resolve().then(() => q);
q.catch((e) => log('chain self', e));
log('sync end');
