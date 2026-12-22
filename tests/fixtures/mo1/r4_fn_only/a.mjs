import { getB } from './b.mjs';
export let count = 0;
export function bump() { count += 1; return getB(); }
