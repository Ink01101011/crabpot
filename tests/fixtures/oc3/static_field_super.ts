const er = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
class A1 { static tag = 'a'; static solo(x: any): any { return ['A', x]; } static me(x: any): any { return [this.tag, x]; } }
class E1 extends A1 { static solo = (x: any): any => ['E', x]; }
class F1 extends E1 { static tag = 'f'; static solo(x: any): any { return super.solo(x); } static me(x: any): any { return super.me(x); } }
class G1 extends F1 { static tag = 'g'; static solo(x: any): any { return super.solo([x]); } }
function p1(): string { return JSON.stringify([F1.solo(1), G1.solo(2), er(() => F1.me(3)), er(() => G1.me(4))]); }
class A2 { static tag = 'a'; static solo(x: any): any { return ['A', x]; } static me(x: any): any { return [this.tag, x]; } }
class E2 extends A2 { static tag = 'e'; static solo = function (this: any, x: any): any { return [this.tag, x]; }; static me = (x: any): any => [E2.tag, x]; }
class F2 extends E2 { static tag = 'f'; static solo(x: any): any { return super.solo(x); } static me(x: any): any { return super.me(x); } }
class G2 extends F2 { static tag = 'g'; static solo(x: any): any { return super.solo([x]); } }
function p2(): string { return JSON.stringify([F2.solo(1), G2.solo(2), er(() => F2.me(3)), er(() => G2.me(4))]); }
class A3 { static tag = 'a'; static solo(x: any): any { return ['A', x]; } static me(x: any): any { return [this.tag, x]; } }
class E3 extends A3 { static get solo(): any { return (x: any) => ['got', x]; } }
class F3 extends E3 { static tag = 'f'; static solo(x: any): any { return super.solo(x); } static me(x: any): any { return super.me(x); } }
class G3 extends F3 { static tag = 'g'; static solo(x: any): any { return super.solo([x]); } }
function p3(): string { return JSON.stringify([F3.solo(1), G3.solo(2), er(() => F3.me(3)), er(() => G3.me(4))]); }
class A4 { static tag = 'a'; static solo(x: any): any { return ['A', x]; } static me(x: any): any { return [this.tag, x]; } }
class E4 extends A4 { static set solo(v: any) { } }
class F4 extends E4 { static tag = 'f'; static solo(x: any): any { return super.solo(x); } static me(x: any): any { return super.me(x); } }
class G4 extends F4 { static tag = 'g'; static solo(x: any): any { return super.solo([x]); } }
function p4(): string { return JSON.stringify([er(() => F4.solo(1)), F4.me(3)]); }
class A5 { static tag = 'a'; static solo(x: any): any { return ['A', x]; } static me(x: any): any { return [this.tag, x]; } }
class E5 extends A5 { static solo: any = 5; static me: any = undefined; }
class F5 extends E5 { static tag = 'f'; static solo(x: any): any { return super.solo(x); } static me(x: any): any { return super.me(x); } }
class G5 extends F5 { static tag = 'g'; static solo(x: any): any { return super.solo([x]); } }
function p5(): string { return JSON.stringify([er(() => F5.solo(1)), er(() => G5.solo(2)), er(() => F5.me(3)), er(() => G5.me(4))]); }
class A6 { static tag = 'a'; static solo(x: any): any { return ['A', x]; } static me(x: any): any { return [this.tag, x]; } }
class E6 extends A6 { static solo: any = null; static me = A6; }
class F6 extends E6 { static tag = 'f'; static solo(x: any): any { return super.solo(x); } static me(x: any): any { return super.me(x); } }
class G6 extends F6 { static tag = 'g'; static solo(x: any): any { return super.solo([x]); } }
function p6(): string { return JSON.stringify([er(() => F6.solo(1)), er(() => F6.me(3))]); }
class A7 { static solo(x: any): any { return ['A', x]; } solo(x: any): any { return ['i', x]; } static me(x: any): any { return x; } }
class E7 extends A7 { static solo = (x: any): any => ['E', x]; }
class F7 extends E7 { static tag = 'f'; static solo(x: any): any { return super.solo(x); } static me(x: any): any { return super.me(x); } }
class G7 extends F7 { static tag = 'g'; static solo(x: any): any { return super.solo([x]); } }
function p7(): string { return JSON.stringify([F7.solo(1), G7.solo(2), new G7().solo(3)]); }
class A8 { static tag = 'a'; static solo(x: any): any { return ['A', x]; } static me(x: any): any { return [this.tag, x]; } }
class D8 extends A8 { static solo = (x: any): any => ['D', x]; }
class E8 extends D8 { static solo(x: any): any { return ['E', super.solo(x)]; } }
class F8 extends E8 { static tag = 'f'; static solo(x: any): any { return super.solo(x); } static me(x: any): any { return super.me(x); } }
class G8 extends F8 { static tag = 'g'; static solo(x: any): any { return super.solo([x]); } }
function p8(): string { return JSON.stringify([F8.solo(1), G8.solo(2), er(() => F8.me(3)), er(() => G8.me(4))]); }
class A9 { static tag = 'a'; static solo(x: any): any { return ['A', x]; } static me(x: any): any { return [this.tag, x]; } }
class E9 extends A9 { static solo: any; } (E9 as any).solo = (x: any) => ['set', x];
class F9 extends E9 { static tag = 'f'; static solo(x: any): any { return super.solo(x); } static me(x: any): any { return super.me(x); } }
class G9 extends F9 { static tag = 'g'; static solo(x: any): any { return super.solo([x]); } }
function p9(): string { return JSON.stringify([F9.solo(1), G9.solo(2), er(() => F9.me(3)), er(() => G9.me(4))]); }
class A10 { solo(x: any): any { return ['A', x]; } }
class E10 extends A10 { solo: any = (x: any): any => ['E', x]; }
class F10 extends E10 { go(x: any): any { return super.solo(x); } }
function p10(): string { const f = new F10(); return JSON.stringify([f.go(1), f.solo(2)]); }
export function probe(): string { return JSON.stringify([p1(), p2(), p3(), p4(), p5(), p6(), p7(), p8(), p9(), p10()]); }
