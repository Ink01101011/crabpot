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
async function f(x) { log('f body', x); if (x) throw new TypeError('bad ' + x); await null; log('never'); }
let p;
try { p = f(1); log('call returned', p instanceof Promise); } catch (e) { log('caught sync', e); }
p.catch((e) => log('rejected with', e, e instanceof TypeError));
log('sync end');
