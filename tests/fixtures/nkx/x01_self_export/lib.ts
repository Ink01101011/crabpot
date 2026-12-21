export const self = 7;
export class C {
  v: number;
  constructor(v: number) { this.v = v; }
  n(): number { return this.v * 100 + self; }
}
