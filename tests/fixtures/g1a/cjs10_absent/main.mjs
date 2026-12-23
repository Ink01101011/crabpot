import { here, absent } from './m.cjs';
export function probe() {
  return `${here} ${absent} ${typeof absent}`;
}
