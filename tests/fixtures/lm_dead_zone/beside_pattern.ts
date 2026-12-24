// A default may name a later parameter beside a pattern: read early it throws, read later it is the parameter.
const call = (f: () => any): any => { try { return f(); } catch (e: any) { return e.message; } };
function last(o: any = { f: () => b }, b: any = 2, { p = 1 }: any = {}): any { return [o.f(), b, p]; }
function first({ p = 1 }: any = {}, o: any = { f: () => b }, b: any = 2): any { return [o.f(), b, p]; }
function between(o: any = { f: () => b }, [p = 1]: any = [], b: any = p + 1): any { b++; return [o.f(), b, p]; }
function direct(o: any = b, b: any = 2, { p }: any = { p: 3 }): any { return [o, b, p]; }
function inside({ q = () => b, r = 4 }: any = {}, b: any = 2): any { return [q(), r, b]; }
function own(o: any = { f: () => b }, b: any = o.f(), { p = 1 }: any = {}): any { return [o.f(), b, p]; }
function caught(o: any = { f: () => b }, b: any = call(o.f)): any { return [b, o.f()]; }
function many(n: number, o: any = { f: () => b }, b: any = n, { p = n }: any = {}): any { return n > 0 ? [o.f(), many(n - 1), p, o.f()] : [o.f(), b]; }
export function probe(): string {
  return [
    call(() => last()), call(() => last(undefined, 5, { p: 6 })), call(() => first({ p: 7 })), call(() => between()), call(() => between(undefined, [4], 9)),
    call(() => direct()), call(() => direct(1)), call(() => inside()), call(() => inside({ r: 1 }, 8)), call(() => own()), call(() => own({ f: () => 3 })),
    call(() => own(undefined, 4)), call(() => caught()), call(() => many(2)),
  ].map((x) => JSON.stringify(x)).join('\n');
}
