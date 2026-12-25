import { tool } from './lib.mjs';
export function probe() {
  return tool.slice(1, 2, 3, 4) + ' ' + tool.slice();
}
