import { Object as P } from './own.ts';
function run(): any { const O = P; const out: any[] = [O.keys({ a: 1 })]; { const O = Object; out.push(O.keys({ b: 1 })); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}
