import { B } from './b.ts';
import { A } from './a.ts';
export function probe() { const b = A.make(); return [b.who(), b instanceof A, new B() instanceof B].join('|'); }
