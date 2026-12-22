const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
const p = new Promise((resolve, reject) => { log('executor', typeof resolve, typeof reject, resolve.length, reject.length); resolve('done'); });
p.then((v) => log('p', v));
const q = new Promise(function (resolve) { resolve('fn expr'); });
q.then((v) => log('q', v));
try { new Promise(5); } catch (e) { log('not a function', e); }
try { new Promise(); } catch (e) { log('missing', e); }
log('sync end');
