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
async function* inner(tag) {
  try {
    const a = yield tag + '-1';
    log(tag, 'inner received', a);
    yield tag + '-2';
    return tag + '-ret';
  } finally {
    log(tag, 'inner finally');
  }
}
async function* outer() {
  const r = yield* inner('x');
  log('outer got', r);
  yield* ['s1', Promise.resolve('s2')];
  yield* inner('y');
  yield 'tail';
}
async function main() {
  const it = outer();
  log('n1', await it.next());
  log('n2', await it.next('sent'));
  for await (const v of it) {
    log('loop', v);
    if (v === 'y-1') break;
  }
  log('after break', await it.next());
}
main().then(() => log('done'));
log('sync end');
