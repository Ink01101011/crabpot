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
async function f() {
  try { await Promise.reject(new Error('inner')); } catch (e) { log('caught', e); }
  try { await { then(_, rej) { rej(new Error('thenable rej')); } }; } catch (e) { log('caught thenable', e); }
  finally { log('finally'); }
  return 'end';
}
f().then((v) => log('f', v));
log('sync end');
