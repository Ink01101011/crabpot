import { Kay, N, Same } from './barrel.ts';
import Q from './lib.ts';
import * as lib from './lib.ts';
function mk(C: any): any { return new C() }
export function probe(): string { return [mk(Kay).x, mk(N).x, mk(Q).x, mk(lib.L).x, new lib.Same('s').x, new Same('t').x, new (Kay as any)().x].map(String).join() }
