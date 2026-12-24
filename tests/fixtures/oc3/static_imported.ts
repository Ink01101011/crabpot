import { A } from './base'; import * as ns from './base'; import { A as Z } from './base';
class B extends A { go(x: any) { return ['Bi', x]; } th(x: any) { return 'i'; } static r() { return [super.go(1), super.th(2)]; } }
export function probe(): string { return JSON.stringify([A.go(1), B.go(2), new B().go(3), B.r(), B.th(4), new B().th(5), ns.A.go(6), Z.go(7), A.solo(8), B.solo(9), ns.A.solo(10)]); }
