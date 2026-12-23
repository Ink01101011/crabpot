import * as O from './own.ts';
function run(): any { const out: any[] = [O.n.length]; { const O = Object; out.push(O.keys({ b: 1 })); } out.push(O.s.length); return out; }
export function probe(): string {
  return JSON.stringify(run());
}
