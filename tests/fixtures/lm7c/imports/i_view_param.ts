import { s } from './own.ts';
function f(s: string, t = s.length): any { return [s.length, s[0], t]; }
function g(t = s.length): any { return [t, s.length, s[0]]; }
function run(): any { return [f('ab'), g(), s.length]; }
export function probe(): string {
  return JSON.stringify(run());
}
