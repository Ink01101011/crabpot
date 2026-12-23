class A {
  static x = 5;
  static run(): number { const g = () => this.x; return g(); }
  static value(): any { return () => this.x; }
  static mapped(): any { return [1, 2].map((v) => { const y = this.x; return y + v; }); }
  static one(a: number): any { const g = () => this.x + a; return g(); }
  static optional(a?: number): any { const g = () => [this.x, a === undefined]; return g().join(); }
  static rest(...xs: number[]): any { const g = () => this.x + xs.length; return g(); }
  static nested(): any { return () => () => this.x; }
  static bump(): number { const g = () => { this.x += 1; return this.x; }; return g(); }
}
class B extends A { static x = 7; }
export function probe(): string {
  const out: any[] = [];
  for (let i = 0; i < 2; i++) out.push(A.run(), B.run(), A.value()(), B.value()(), A.mapped().join(), A.one(1), A.optional(), A.optional(1), A.rest(1, 2), A.nested()()(), A.bump(), B.bump());
  return out.join("|");
}
