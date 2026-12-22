const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
const pending = new Promise(() => {});
Promise.race([pending, Promise.resolve('second'), 'third']).then((v) => log('race', v));
Promise.race([Promise.reject(new Error('first fails')), Promise.resolve('late')]).catch((e) => log('race rejects', e));
Promise.race(['plain', Promise.resolve('p')]).then((v) => log('plain first', v));
Promise.race([]).then(() => log('never'));
log('sync end');
