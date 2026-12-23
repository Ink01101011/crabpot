// J105-LM8b: a module class named like the builtin.
export class Set {
  has(_x: string): any {
    return 'c';
  }
}
const mine = new Set();
export function moduleClass(): string {
  let r = '';
  for (let i = 0; i < 2; i++) r += mine.has('q') + 1;
  return r;
}
export function probe(): string {
  return moduleClass();
}
