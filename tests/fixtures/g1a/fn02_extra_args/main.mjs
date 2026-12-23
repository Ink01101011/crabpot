import { tool } from './lib.mjs';
export function probe() {
  return tool.split('a', 'b', 'c', 'd') + ' ' + tool('t');
}
