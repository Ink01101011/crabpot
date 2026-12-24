class E1 extends Error { static from(m: string) { return new E1('f' + m); } from(m: string) { return 'i' + m; } }
class T { x: number; static from(x: number) { return new T(x); } constructor(x: number) { this.x = x; } from(o: T) { return this.x - o.x; } static cmp = 1; private static hid(x: any) { return x; } hid(x: any) { return T.hid(x) + 1; } }
class V { static a = V.mk(1); static b: any; static { this.b = this.mk(2); } static mk(x: any) { return ['mk', x]; } mk(x: any) { return ['i', x]; } }
export function probe(): string { return JSON.stringify([E1.from('a').message, new E1('q').from('b'), T.from(3).from(T.from(1)), new T(1).hid(1), V.a, V.b, new V().mk(3)]); }
