const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
async function delay(x) { await null; return x; }
async function seq(xs) {
  const out = [];
  for (const x of xs) { out.push(await delay(x * 2)); log('seq step', x); }
  let i = 0;
  while (i < 2) { i = i + await delay(1); log('while', i); }
  return out;
}
async function par(xs) {
  const ps = xs.map((x) => delay(x * 3));
  log('par started');
  return Promise.all(ps);
}
seq([1, 2]).then((v) => log('seq', v));
par([1, 2]).then((v) => log('par', v));
log('sync end');
