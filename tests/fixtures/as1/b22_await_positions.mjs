const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
async function v(x) { await null; log('v', x); return x; }
async function f(c) {
  const t = c ? await v('yes') : await v('no');
  const arr = [await v(1), await v(2)];
  const obj = { a: await v('a'), b: await v('b') };
  const s = `${await v('s1')}-${await v('s2')}`;
  const sum = (await v(3)) + (await v(4));
  return [t, arr, obj, s, sum];
}
f(true).then((r) => log('result', r));
log('sync end');
