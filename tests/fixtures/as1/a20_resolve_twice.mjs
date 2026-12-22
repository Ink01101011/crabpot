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
new Promise((res, rej) => { res(1); res(2); rej(new Error('no')); }).then((v) => log('first wins', v));
new Promise((res, rej) => { rej(new Error('rej first')); res(2); }).catch((e) => log('rej first', e));
let r1;
const p = new Promise((r) => { r1 = r; });
r1(Promise.resolve('adopted'));
r1('ignored');
p.then((v) => log('locked in', v));
log('sync end');
