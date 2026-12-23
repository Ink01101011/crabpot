import greet, { version } from './m.cjs';
export function probe() {
  return `${greet('x')} ${version}`;
}
