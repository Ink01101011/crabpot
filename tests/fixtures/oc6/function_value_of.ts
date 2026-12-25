// job105: the number of a function is its own `valueOf`'s answer, a class's its static one's.
const t = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
const f: any = (x: any) => x; f.valueOf = () => 9;
const p: any = () => 1; const bad: any = () => 1; bad.valueOf = () => ({});
for (const v of [f, p, bad]) console.log(String(t(() => Number(v))), t(() => v + 1 === 10), t(() => (v + '').length < 9), t(() => v - 1), t(() => v * 2), t(() => v > 5), t(() => Math.max(v, 1)), t(() => v == 9), t(() => +v), t(() => isNaN(v)));
console.log([1,2,3][f - 8], t(() => "abcdefghijkl".at(f)), t(() => "x".repeat(f)), t(() => new Date(f).getTime()), t(() => ({ "5": 1, "string": 2 } as any)[f - 4]), t(() => f < 10), t(() => [3, f, 1].map(Number).join()), t(() => Math.floor(f)));
class C { static valueOf() { return 9; } } class F2 extends C {} class S { static x = 9; static valueOf() { return this.x; } }
for (const v of [C, F2, S] as any[]) console.log(t(() => Number(v)), t(() => v * 2), t(() => v > 5), t(() => v + 1), t(() => v == 9), t(() => -v), t(() => [1, 2, 3].at(v - 8)), t(() => Math.max(v, 2)));
