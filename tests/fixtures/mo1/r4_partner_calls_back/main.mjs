import { fromA } from './a.mjs';
import { fromB } from './b.mjs';
export function probe() { return fromA + '|' + fromB; }
