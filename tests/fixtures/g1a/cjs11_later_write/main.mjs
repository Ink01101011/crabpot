import whole, { x, bump } from './m.cjs';
export function probe() {
  const before = x;
  bump();
  return `${before} ${x} ${whole.x}`;
}
