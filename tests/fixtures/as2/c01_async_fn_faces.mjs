const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (typeof x === 'bigint') return `${x}n`;
  if (typeof x === 'symbol') return x.toString();
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x, (k, v) => v instanceof Error ? `${v.name}: ${v.message}` : v === undefined ? '<undefined>' : v); } catch (e) { return String(x); }
}
async function af(a, b) {}
const aa = async (x) => x;
const o = { async m(k) { return k; } };
log('typeof', typeof af, af.length, JSON.stringify(af.name), aa.length, JSON.stringify(aa.name), typeof o.m, o.m.length);
log('toString tag', Object.prototype.toString.call(af), Object.prototype.toString.call(aa));
log('ctor name', af.constructor.name, aa.constructor.name);
log('String', String(af), String(aa));
log('call', af(1, 2) instanceof Promise, aa(3) instanceof Promise);
log('sync end');
