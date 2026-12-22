const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
class Bad {
  constructor() { this.then = (res, rej) => rej(new Error('assigned then rejects')); }
}
class Plain {
  constructor() { this.then = 5; }
}
async function f() { try { await new Bad(); } catch (e) { log('caught', e); } return 'after'; }
f().then((v) => log(v));
Promise.resolve(new Plain()).then((v) => log('not callable then', v.then));
log('sync end');
