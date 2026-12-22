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
Promise.resolve(1).finally(() => { log('f1 handler'); return 99; }).then((v) => log('f1 then', v));
Promise.reject(new Error('r')).finally(() => log('f2 handler')).catch((e) => log('f2 catch', e));
Promise.resolve(1).finally(() => { throw new Error('from finally'); }).catch((e) => log('f3 catch', e));
Promise.resolve(1).finally(() => Promise.reject(new Error('finally rej'))).catch((e) => log('f4 catch', e));
Promise.resolve(1).finally((...a) => log('f5 args', a.length)).then((v) => log('f5', v));
Promise.resolve(1).finally(5).then((v) => log('f6 non-callable', v));
Promise.resolve().then(() => log('t1')).then(() => log('t2')).then(() => log('t3')).then(() => log('t4')).then(() => log('t5'));
log('sync end');
