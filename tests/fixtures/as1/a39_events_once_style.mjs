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
const listeners = {};
const em = { on(n, f) { (listeners[n] ??= []).push(f); }, emit(n, ...a) { for (const f of listeners[n] ?? []) f(...a); } };
function once(e, n) { return new Promise((resolve, reject) => { e.on(n, (...args) => resolve(args)); e.on('error', reject); }); }
once(em, 'ready').then((v) => log('ready', v));
log('before emit');
em.emit('ready', 1, 2);
log('after emit');
const p2 = once(em, 'x');
em.emit('error', new Error('fail'));
p2.catch((e) => log('p2', e));
log('sync end');
