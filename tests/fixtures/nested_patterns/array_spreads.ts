const t = (f: any) => { try { return JSON.stringify(f()); } catch (e: any) { return e.name + ': ' + e.message; } };
export function probe() {
  const one: any[] = [3], none: any[] = [], neg: any[] = [1.5], many = [1, 2], str: any[] = ['5'], un: any[] = [undefined]; const nl: any = null;
  const h = new Array(...one); const len = (f: any) => f; const out: any[] = [h.length, 0 in h, [...h], new Array(...none), Array(...many), new Array(...many, 3), new Array(...one, ...none).length, new Array(...str), Array(...un).length, Array(...'ab'), new Array(...new Set([4])).length, new Array<number>(...one).fill(7), Array(...one).fill(0).map((_, i) => i)];
  out.push(t(() => new Array(...neg)), t(() => Array(...[-1])), t(() => Array(...nl)), t(() => new Array(...(5 as any)))); const a = Array(...many); a.push(9); out.push(a, many, len(1));
  return JSON.stringify(out);
}
