class A { static count = 1; static bump() { return A.count + 1; } }
class B extends A { static extra = 'e'; }
export function probe() { const before = [B.count, A.count, B.bump(), (B as any).extra].join(','); (B as any).count = 5; return [before, B.count, A.count, Object.keys(B).join(), Object.keys(A).join()].join('|'); }
