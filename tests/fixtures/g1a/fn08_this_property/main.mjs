import { tool } from './lib.mjs';
export function probe() {
  return `${tool.get(1, 2)} ${tool.get(1, 2, 3)}`;
}
