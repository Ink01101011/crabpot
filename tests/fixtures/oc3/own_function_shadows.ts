export function f(i: number) { const RegExp = { test: (s: string) => s === 'x' }; const String = { trim: () => i, map: (g: any) => g(i) }; return [RegExp.test('x'), String.trim(), String.map((q: any) => q + 1), /x/.test('x'), ' a '.trim(), [i].map((q) => q + 1)]; }
function test(x: any) { return ['mod', x]; }
export function s() { const o = { test }; const q: any = o; return [o.test(3), q.test(4)]; }
export function probe(): string { return JSON.stringify([f(0), f(1), s()]); }
