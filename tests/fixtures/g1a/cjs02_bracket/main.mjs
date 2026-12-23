import { a, "a-b" as ab, c } from './m.cjs';
export function probe() {
  return `${a} ${ab} ${c}`;
}
