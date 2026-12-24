// A function's and a class's name as the source means it: a letter Python folds or cannot hold, and an escape.
function ﬁx(a: number): number { return a; }
function \u0041bc(a: number): number { return a; }
function \u{5a}ed(): void {}
class Étude { a = 1; }
class Ａｂ { a = 1; }
class $q { a = 1; }
async function e\u0301t\u00e9(): Promise<void> {}
const Ｎ = (a: number): number => a;
const คำ = (): number => 1;
const 한글 = function (): number { return 2; };
let ſ: any = null;
ſ = (x: any, y: any): any => x;
const o: any = { \u0066n: (a: any) => a, ünï: () => 1 };
function outer(): any { const inneŕ = () => 3; class Ünter { b = 2; } return [inneŕ, Ünter]; }
export function probe(): string {
  const all: any[] = [ﬁx, Abc, Zed, Étude, Ａｂ, $q, e\u0301té, Ｎ, คำ, 한글, ſ, o.fn, o.ünï, ...outer(), ...outer()];
  return JSON.stringify([all.map((f) => f.name), all.map((f) => String(f)), all.map((f) => `${f}`.length)]);
}
