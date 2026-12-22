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
const slow = new Promise((r) => setTimeout(() => r('slow'), 10));
Promise.race([slow, 'plain', Promise.resolve('resolved')]).then((v) => log('race1', v));
Promise.race([Promise.reject(new Error('rej')), Promise.resolve('ok')]).then((v) => log('race2 ok', v), (e) => log('race2 rejected', e));
Promise.race([slow, Promise.resolve('second')]).then((v) => log('race3', v));
Promise.resolve().then(() => log('t1')).then(() => log('t2')).then(() => log('t3'));
log('sync end');
