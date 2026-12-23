class A { in(x: number): string { return 'A' + x; } static from(): string { return 'A.from'; } }
class B extends A {
  in(x: number): string { return 'B' + super.in(x); }
  static from(): string { return 'B>' + super.from(); }
}
export function probe(): string {
  const b: A = new B();
  return JSON.stringify([b.in(1), new A().in(2), B.from(), A.from(), b instanceof A]);
}
