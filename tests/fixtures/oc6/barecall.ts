class A { n = 2; m(k: number) { return this.n * k; } w() { this.n = 9; } free(k: number) { return k + 1; } run() { const out: string[] = []; for (const f of [this.m, this.w, this.free] as any[]) { try { out.push(String(f(1))); } catch (e: any) { out.push(e.message); } } return out.join('|'); } }
console.log(new A().run());
export {};
