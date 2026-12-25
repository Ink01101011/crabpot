const t = (f: any) => { try { return JSON.stringify(f()); } catch (e: any) { return e.name + ':' + e.message; } };
class K { valueOf() { return 9; } }
class T { valueOf() { return 9; } toString() { return 'x'; } }
class U extends T { }
class E2 extends Error { valueOf() { return 9; } }
function f9(): any { return 1; } (f9 as any).valueOf = () => 9;
const er: any = new RangeError('bad'); 
const mp: any = new Map(); 
const pr: any = Object.create({ a: 1 }); pr.valueOf = () => 9;
const nu: any = Object.create(null); nu.valueOf = () => 9;
const fr: any = Object.freeze({ valueOf: () => 9 });
const px: any = new Proxy({ valueOf: () => 9 }, {});
function F(this: any) { this.valueOf = () => 9; }
const ps: any = Object.create({ toString() { return 'p'; }, valueOf() { return 9; } });
const vs: any[] = [new (F as any)(), ps, { valueOf: () => 4 }, [7], '9', ' 9 ', '', 4.7, -5, -0.5, 1, 1.5, true, new Date(5), { toString() { return '8'; } }, { toString: null, valueOf: () => 9 }, { toString: () => 'q', valueOf: () => 9 }, new K(), new T(), new U(), [[8]], [], new E2('m'), pr, nu, fr, { valueOf: () => 9, [Symbol.toStringTag]: 'Z' }, { toString: () => '9', [Symbol.toStringTag]: 'Z' }];
let i = 0; for (const v of vs) console.log(i++, t(() => ([1] as any).with(v, 0)));
class B { v = 1; valueOf() { return 9; } } class C extends B { } class D { toString: any = () => 'f'; valueOf() { return 9; } }

function mk(): any { class L { valueOf() { return 9; } } return new L(); }
class S { static x = 1; valueOf() { return 9; } get toString(): any { return () => 'g'; } }
for (const v of [new B(), new C(), new D(), mk(), new S()] as any[]) console.log(t(() => [1].with(v, 0)));
