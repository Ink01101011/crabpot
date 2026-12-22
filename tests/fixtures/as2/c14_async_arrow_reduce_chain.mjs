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
const steps = [1, 2, 3, 4];
const add = async (acc, n) => {
  await null;
  log('add', n);
  return acc + n;
};
const total = steps.reduce((p, n) => p.then((acc) => add(acc, n)), Promise.resolve(0));
total.then((v) => log('total', v));
const delayed = (v, ms) => new Promise((r) => setTimeout(() => r(v), ms));
const pick = async (xs) => (await Promise.all(xs.map((x, i) => delayed(x * 10, 5 * (xs.length - i))))).filter((y) => y > 10);
pick([1, 2, 3]).then((ys) => log('picked', ys));
log('sync end');
