import { Leaf } from './leaf.ts';
import { Base } from './base.ts';
export function probe() { return [Base.leaf().tag(), new Leaf() instanceof Base].join('|'); }
