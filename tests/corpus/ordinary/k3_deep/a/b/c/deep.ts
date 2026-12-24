import { registry } from '../../registry.ts';
export class Deep { constructor(tag: string) { registry.push('deep:' + tag); } }
export function recurse(n: number): number { registry.push('r' + n); return n <= 0 ? 0 : n + recurse(n - 1); }
