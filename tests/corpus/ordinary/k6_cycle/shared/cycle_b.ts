import { A } from './cycle_a.ts';
export class B { static tag = 'b'; peer(): string { return 'B>' + A.tag; } }
export const fromB = () => new A().peer();
