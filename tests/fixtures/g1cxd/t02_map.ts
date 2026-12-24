class P { x: any; constructor(x: string) { this.x = x } }
class Q { s: string; constructor(a: number, b: number) { this.s = String(a) + String(b) } }
const M: Record<string, any> = { p: P, q: Q };
export function probe(): string { return String(new M['p']().x) + new M['q']().s + new M['q'](1).s + new M.q(1, 2, 3).s }
