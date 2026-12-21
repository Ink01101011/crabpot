class C {
  v: number;
  constructor(ｓｅｌｆ: number) { this.v = ｓｅｌｆ; }
  get(): number { return this.v; }
}
export function probe(): string {
  return JSON.stringify([new C(4).get()]);
}
