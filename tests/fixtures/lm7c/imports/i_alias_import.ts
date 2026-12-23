import { O } from './own.ts';
function run(): any { const out: any[] = [O.keys({ a: 1 })]; { const O = Object; out.push(O.keys({ b: 1 })); } out.push(O.keys({ c: 1 })); return out; }
export function probe(): string {
  return JSON.stringify(run());
}
