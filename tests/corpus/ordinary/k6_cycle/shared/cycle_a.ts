import { B } from './cycle_b.ts';
export class A { peer(): string { return 'A>' + B.tag; } static tag = 'a'; }
export const fromA = () => new B().peer();
