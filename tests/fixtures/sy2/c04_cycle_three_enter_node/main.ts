import { Node } from './node.ts';
import { Seq } from './seq.ts';
export function probe() { const s = new Seq(); return [s.kind(), s.seq(), new Node().seq()].join('|'); }
