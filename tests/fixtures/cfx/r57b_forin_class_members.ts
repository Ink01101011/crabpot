// J105-CFX: for-in over a compiled class whose members are fields, methods, accessors, static and async methods: no own enumerable key; and over one of its instances.
class A {
  x = 1;
  m(): number { return this.x; }
  static s(): number { return 2; }
  get g(): number { return 3; }
  async am(): Promise<number> { return 4; }
}
export function probe(): string {
  const out: string[] = [];
  for (const k in A) out.push(k);
  out.push(";");
  for (const k in new A()) out.push(k);
  return out.join(",");
}
