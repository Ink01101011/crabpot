const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
class Api {
  static async fetch(id) { await null; return { id, ok: true }; }
  static async many(ids) { return Promise.all(ids.map((i) => Api.fetch(i))); }
}
Api.fetch(1).then((v) => log('one', v));
Api.many([2, 3]).then((v) => log('many', v));
log('sync end');
