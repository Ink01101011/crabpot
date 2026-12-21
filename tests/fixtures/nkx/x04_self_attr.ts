class C {
  self: number;
  constructor() { this.self = 4; }
  me(): number { return this.self + 1; }
}
export function probe(): string {
  const o = { self: 2 };
  const c = new C();
  return JSON.stringify([o.self, c.self, c.me(), Object.keys(o)]);
}
