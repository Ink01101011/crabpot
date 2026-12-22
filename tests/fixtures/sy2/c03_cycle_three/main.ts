import { Seq } from './seq.ts';
import { Node } from './node.ts';
export function probe() { const s = new Seq(); return [s.kind(), s.seq(), new Node().seq()].join('|'); }
