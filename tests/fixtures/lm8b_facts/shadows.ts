// J105-LM8b: `Set` named by an import, a parameter and a local: no builtin's, so its `has` answers what it likes.
import { Set as Imported } from './own_set.js';

export function local(): string {
  class Set { has(_x: string): any { return 'l'; } }
  const s = new Set();
  let r = '';
  for (let i = 0; i < 2; i++) r += s.has('q') + 1;
  return r + s.has('q') + 1;
}

export function parameter(Set: any): string {
  const s = new Set(['a']);
  let r = '';
  for (let i = 0; i < 2; i++) r += (s.has('q') ? 'T' : 'F') + s.has('q') + 1;
  return r;
}

export function imported(): string {
  const s: any = new Imported();
  let r = '';
  for (let i = 0; i < 2; i++) r += (s.has('q') ? 'T' : 'F') + s.has('q') + 1;
  return r;
}

export function probe(): string {
  return [local(), parameter(Imported), imported()].join('\n');
}
