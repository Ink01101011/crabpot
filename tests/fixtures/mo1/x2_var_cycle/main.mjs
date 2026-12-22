import { seen, w } from './a.mjs';
import { readW } from './b.mjs';
export function probe() { return seen + '|' + readW() + '|' + w; }
