import { tool } from './lib.mjs';
export function probe() {
  return `${tool.has('yes')} ${tool.has('no')}`;
}
