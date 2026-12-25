class K { q: any; constructor(k: any, ...[a, { b }]: any[]) { this.q = [k, a, b]; } m(...[x, ...r]: any[]) { return [x, r]; } static s(...{ length, 0: z }: any[]) { return [length, z]; } }
function f(a: any, { b = a }: any, ...[c = b, [d] = [c], ...e]: any[]) { return [a, b, c, d, e]; }
function* g(...[a, b = a]: any[]) { yield a; yield b; }
export const top = (...[a, { b }]: any[]) => a + b;
export function probe() {
  const o = { m(...[a, b]: any[]) { return b - a; } }; const h = function (...[a, { z = 1 } = {}]: any[]) { return a + z; };
  const t = (fn: any) => { try { return fn(); } catch (e: any) { return e.name + ': ' + e.message; } };
  return JSON.stringify([new K(1, 2, { b: 3 }).q, new K(0, 0, {}).m(1, 2, 3), K.s(7, 8), f(1, {}), f(1, { b: 2 }, 3, [4], 5, 6), [...g(1)], top(1, { b: 2 }), o.m(1, 5), h(3), h(3, { z: 4 }), f.length, h.length,
    t(() => top(1)), t(() => new K(1, 2, null)), t(() => f(1, {}, 2, null)), [1, 2].map((...[a, i, { length }]: any[]) => a + i + length), 'ab'.replace(/(a)(b)/, (...[, x, y]: any[]) => y + x), ((...[]) => 'none')(...[1])]);
}
