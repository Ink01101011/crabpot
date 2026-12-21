export function ｓｅｌｆ(x: number): number { return x + 1; }
export class C {
  v: number;
  constructor(v: number) { this.v = v; }
  n(): number { return this.v * 100 + ｓｅｌｆ(this.v); }
}
