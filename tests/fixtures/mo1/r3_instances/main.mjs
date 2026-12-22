import c from 'counter';
import e from 'esmpkg';
import use from './use.cjs';
export function probe() {
  const first = c.hit();
  const second = use.again();
  return [first, second, use.same(c), typeof e, e.kind].join(",");
}
