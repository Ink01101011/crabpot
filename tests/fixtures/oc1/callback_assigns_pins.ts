const t = (f: any) => { try { return f(); } catch (e: any) { return e.name + ':' + e.message; } };
export function probe(): string {
  const p1 = () => { let t = 0; const m = [1, 2].map((v) => (t = t + v)); return [m, t]; };
  const p2 = () => { let a = 0; let b = 0; const w = [[1, 2]].map((p) => ([a, b] = p)); return [w, a, b]; };
  const p3 = () => { let a = 0; const r = [1, 2].map((v) => (a = v, v)); return [r, a]; };
  const p4 = () => { let a = 0; const r = [1, 2, 3].filter((v) => (a++, v > 1)); return [r, a]; };
  const p5 = () => { let n = 0; return [[1].map((k) => (n += k))[0], [1].map((k) => n++ + k)[0], n]; };
  const p6 = (xs: number[]) => { let n = 0; xs.filter((x) => x > 0 && n++ >= 0); return n; };
  const p7 = (xs: any[]) => { let a: any; xs.forEach((x) => ({ a } = x)); return a; };
  const p8 = (xs: string[]) => { let n: any = null; return xs.map((k) => (n ??= k)); };
  return JSON.stringify([p1(), p2(), p3(), p4(), p5(), p6([1, -1, 2]), p7([{ a: 1 }, { a: 2 }]), t(() => p7([null])), p8(['x', 'y'])]);
}
