const er = (f: any) => { try { return f(); } catch (e: any) { return e.name + ': ' + e.message; } };
class K { n = 1; } class T { toString() { return 'x'; } } class U extends T { }
function F(this: any) { this.a = 1; } class P { }
const vs: any[] = [new (F as any)(), Object.create({ a: 1 }), {}, { toString: 1 }, [1], new K(), new U(), 'a', 5, true, null, new Date(5), new Error('m'), new Map(), new Set(), new WeakMap(), new WeakSet(), Object.create(null), Object.create({ toString() { return 'p'; } })];
function probe(): any {
  return vs.map((v) => [er(() => Object.defineProperty({}, 'a', { get: v } as any) && 1), er(() => Object.setPrototypeOf({}, v) && 1)].join(' ; ')).join('\n');
}
console.log(probe());
