class C {
  static s(a: number): string { return typeof a; }
  static two(a: number, b: number): string { return String(a) + String(b); }
}
export function probe(): string {
  return [(C.s as any)(), (C.s as any)(1, 2), (C.two satisfies any)(5), (C.two as any)(1, 2, 3), C.two(3, 4)].join('|');
}
