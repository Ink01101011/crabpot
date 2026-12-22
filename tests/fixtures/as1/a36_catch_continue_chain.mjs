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
Promise.reject(new Error('one')).catch((e) => { log('catch', e); return 'recovered'; }).then((v) => log('then', v)).catch(() => log('never'));
Promise.resolve(1).then(() => { throw new SyntaxError('two'); }).then(() => log('skipped')).catch((e) => log('catch2', e, e instanceof SyntaxError));
log('sync end');
