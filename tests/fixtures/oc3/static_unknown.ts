class A { static nope2 = 1; static ok(x: any) { return x; } only(x: any) { return ['i', x]; } }
class B extends A {} class E1 extends Error { static q() { return 1; } }
const t = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
(A as any).late = (x: any) => ['late', x];
export function probe(): string { return JSON.stringify([t(() => (A as any).nope(1)), t(() => (B as any).nope(1)), t(() => (A as any).only(1)), t(() => (A as any).nope2(1)), B.ok(3), (A as any).late(4), (B as any).late(5), t(() => (E1 as any).nope(1)), E1.q(), t(() => (A.ok as any)())]); }
