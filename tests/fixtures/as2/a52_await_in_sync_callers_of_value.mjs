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
// zod's shape: a parse that returns a value, or a promise when a check is async
function parse(v, checks) { const out = []; let proms = []; for (const c of checks) { const r = c(v); if (r instanceof Promise) proms.push(r.then((x) => out.push(x))); else out.push(r); } return proms.length ? Promise.all(proms).then(() => out) : out; }
log('sync', parse(1, [(x) => x + 1, (x) => x + 2]));
const p = parse(1, [(x) => x + 1, async (x) => x + 2, (x) => Promise.resolve(x + 3)]);
log('async is promise', p instanceof Promise);
p.then((v) => log('async', v));
log('sync end');
