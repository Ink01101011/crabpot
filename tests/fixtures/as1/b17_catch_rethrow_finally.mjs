const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
Promise.reject(new Error('first')).catch((e) => { log('catch', e); throw new Error('second'); }).catch((e) => log('second catch', e));
Promise.resolve('keep').finally(() => 'ignored').then((v) => log('finally keeps', v));
Promise.resolve('x').finally(() => { throw new Error('finally throws'); }).catch((e) => log('replaced', e));
Promise.reject(new Error('r')).finally(() => log('finally on reject')).catch((e) => log('still rejected', e));
Promise.resolve(1).finally(() => new Promise((res) => res('slow'))).then((v) => log('after promise finally', v));
log('sync end');
