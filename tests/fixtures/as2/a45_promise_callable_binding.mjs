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
const fns = [async (x) => x + 1, (x) => Promise.resolve(x * 2), (x) => x - 1];
async function useAll(v) { const out = []; for (const fn of fns) { const r = fn(v); out.push(r instanceof Promise ? await r : r); } return out; }
useAll(10).then((v) => log('out', v));
const held = fns[0];
log('held is function', typeof held, held.length, JSON.stringify(held.name));
log('sync end');
