const S = globalThis.String; const pi2 = { parseInt: globalThis.parseInt }.parseInt;
let calls = 0;
const er = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
function shadow(String: any, parseInt: any) { return [String(1), globalThis.String(1), parseInt('9'), globalThis.parseInt('9'), [7, 8].map(globalThis.String), [7].map(String)]; }
class K { S = globalThis.Number; static F = globalThis.isFinite; go(x: any) { return this.S(x); } }
export function probe(): string {
  const isNaN = (x: any) => 'mine'; const g: any = globalThis.String; const o = { f: globalThis.Boolean, String: (x: any) => 'own' + x };
  const mk = () => { const globalThis: any = { String: (x: any) => 'L' + x }; const T = globalThis.String; return [globalThis.String(2), T(3)]; }; const local = mk();
  return JSON.stringify([S(6), S(), g(null), S([1, [2]]), S === globalThis.String, S === String, typeof S, typeof globalThis.isNaN, pi2('11', 2), shadow((x: any) => 'P' + x, () => 0), new K().go('4'), K.F(1 / 0), isNaN(1), globalThis.isNaN(NaN), globalThis.isNaN(undefined as any), o.f(''), o.f('a'), o.String(1), local,
    globalThis.Number(), globalThis.Number(null), globalThis.Number(' 0x10 '), globalThis.String(-0), globalThis.String({}), globalThis.Boolean(NaN), globalThis.parseFloat('.5e1z'), globalThis.isFinite('12' as any), ['1', '2', '3'].map(globalThis.parseInt), [0, 1, ''].filter(globalThis.Boolean), globalThis.String((calls++, calls)), er(() => globalThis.Number(1n as any)), S.name, S.length, `${globalThis.Number('3') + 1}`, globalThis.String(1) + 1]);
}
