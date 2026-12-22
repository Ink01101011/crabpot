const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
const p = Promise.try((a, b) => { log('called at once', a, b); return a + b; }, 2, 3);
p.then((v) => log('try value', v));
Promise.try(() => { throw new Error('sync throw'); }).catch((e) => log('try rejection', e));
Promise.try(() => Promise.resolve('inner')).then((v) => log('try adopts', v));
log('sync end');
