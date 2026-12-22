const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
const thenable = { then(res, rej) { log('then called'); res('from thenable'); } };
Promise.resolve(thenable).then((v) => log('resolve adopts', v));
Promise.resolve(1).then(() => thenable).then((v) => log('handler adopts', v));
const bad = { then(res, rej) { rej(new Error('thenable rejects')); } };
Promise.resolve(bad).catch((e) => log('caught', e));
const throwing = { then() { throw new Error('then throws'); } };
Promise.resolve(throwing).catch((e) => log('throwing', e));
const late = { then(res) { res('a'); throw new Error('ignored'); } };
Promise.resolve(late).then((v) => log('late', v));
log('sync end');
