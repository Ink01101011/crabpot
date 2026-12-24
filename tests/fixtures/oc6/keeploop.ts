class E { hs: any[] = []; on(h: any) { this.hs.push(h); } go() { for (let i = 0; i < 3; i++) this.on(this.m); for (const k of [1, 2]) { this.on(this.w.bind(this, k)); this.on(this.a); } const out: string[] = []; for (const h of this.hs) { try { out.push(String(h(5))); } catch (e: any) { out.push(e.message); } } return out.join('|'); } n = 3; m(v: number) { return this.n + v; } w(k: number, v: number) { return this.n * k + v; } a = (v: number) => this.n - v; }
console.log(new E().go());
export {};
