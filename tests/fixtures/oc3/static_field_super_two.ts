import { E } from './static_field_super_two_lib.ts';
class F extends E { static tag = 'f'; static solo(x: any): any { return super.solo(x); } static me(x: any): any { return super.me(x); } } class G extends F { static tag = 'g'; static solo(x: any): any { return super.solo([x]); } }
export function probe(): string { return JSON.stringify([F.solo(1), G.solo(2), F.me(3), G.me(4)]); }
