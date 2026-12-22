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
const sleep = (ms, v) => new Promise((resolve) => setTimeout(resolve, ms, v));
const timeout = (ms) => new Promise((_, reject) => setTimeout(() => reject(new Error('timed out after ' + ms)), ms));
async function main() {
  log('start');
  const a = await sleep(5, 'a');
  log('slept', a);
  const fast = await Promise.race([sleep(5, 'fast'), timeout(40)]);
  log('race', fast);
  try {
    await Promise.race([sleep(60, 'slow'), timeout(10)]);
  } catch (e) {
    log('caught', e);
  }
  const all = await Promise.all([sleep(15, 1), sleep(5, 2), 3]);
  log('all', all);
  return 'done';
}
main().then((v) => log('main', v));
log('sync end');
