import { A } from './a.ts';
export function probe() { const b = A.make(); return [b.who(), b instanceof A].join('|'); }
