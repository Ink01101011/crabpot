import { O } from './own.ts';
function f(O: any): any { return O.keys({ z: 1 }); }
function run(): any { return [O.keys({}), f(Object), f({ keys: () => 'p' }), O.keys({})]; }
export function probe(): string {
  return JSON.stringify(run());
}
