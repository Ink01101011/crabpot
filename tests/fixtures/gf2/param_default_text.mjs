const g = { x: 1 };
function literal({ x } = { x: 1 }) { return x; }
function named({ x } = g) { return x; }
function missing({ x } = g.y) { return x; }
function empty({ x: q } = {}) { return q; }
function rest({ ...r } = { x: 1 }) { return r; }
function nested({ x: { z } } = { x: 1 }) { return z; }
function hollow({ a: {} } = { a: 1 }) { return 1; }
function first({ x = 3 } = { x: 1 }) { return x; }
function second({ x }, { y } = {}) { return [x, y]; }
function plain({ x }) { return x; }
function plainHollow({ a: {} }) { return 1; }
function list([x] = [1]) { return x; }
const arrow = ({ x } = { x: 1 }) => x;
function* made({ x } = { x: 1 }) { yield x; }
class C {
  constructor({ x } = { x: 1 }) { this.x = x; }
  read({ x } = { x: 2 }) { return x; }
}
export function probe() {
  const out = [];
  const t = (n, f) => { let r; try { r = JSON.stringify(f()); } catch (e) { r = e.name + ': ' + e.message; } out.push(n + ' ' + r); };
  for (const f of [literal, named, missing, empty, rest, nested, first, plain, list, arrow]) {
    t(f.name + ' null', () => f(null));
    t(f.name + ' none', () => f());
    t(f.name + ' given', () => f([{ z: 7 }]));
  }
  t('hollow null', () => hollow(null));
  t('hollow in', () => hollow({ a: null }));
  t('hollow none', () => hollow());
  t('plain hollow in', () => plainHollow({ a: null }));
  t('second null', () => second({ x: 1 }, null));
  t('second first', () => second(null));
  t('second none', () => second({ x: 1 }));
  t('generator', () => [...made(null)]);
  t('constructor', () => new C(null));
  t('method', () => new C().read(null));
  t('callback', () => [null].map(({ x } = { x: 1 }) => x));
  return out.join('\n');
}
