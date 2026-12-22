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
for (const v of [undefined, 5, 'code', null, {}]) {
  try { setTimeout(v, 1); } catch (e) { log(JSON.stringify(String(v)), e.name, e.code, JSON.stringify(e.message)); }
}
try { queueMicrotask(5); } catch (e) { log('queueMicrotask(5)', e.name, e.code, JSON.stringify(e.message)); }
try { setImmediate('x'); } catch (e) { log('setImmediate(x)', e.name, e.code, JSON.stringify(e.message)); }
try { setInterval(); } catch (e) { log('setInterval()', e.name, e.code, JSON.stringify(e.message)); }
log('sync end');
