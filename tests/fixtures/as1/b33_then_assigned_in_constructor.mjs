const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
class Th {
  constructor(v) { this.v = v; this.then = (res) => res(this.v * 2); }
}
async function viaAwait() { const v = await new Th(1); return v; }
async function viaReturn() { return new Th(2); }
viaAwait().then((v) => log('await adopts', v, typeof v));
viaReturn().then((v) => log('return adopts', v));
Promise.resolve(new Th(3)).then((v) => log('resolve adopts', v));
Promise.resolve(0).then(() => new Th(4)).then((v) => log('handler adopts', v));
log('sync end');
