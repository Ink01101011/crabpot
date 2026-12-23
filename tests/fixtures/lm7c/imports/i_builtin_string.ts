import { String } from './own.ts';
function run(): any { const S = String; return [S(1), String(2), ['a', 'b'].map(String)]; }
export function probe(): string {
  return JSON.stringify(run());
}
