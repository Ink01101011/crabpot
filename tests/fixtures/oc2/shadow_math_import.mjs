import { Math } from './own.mjs';
const { sqrt } = Math;
export function probe() {
  const { PI } = Math;
  return JSON.stringify([typeof sqrt, typeof PI, typeof Math.sqrt]);
}
