class C {
  static f = 1.5;
  static g = 2.0;
  static u: number | undefined;
  static half(): number { return C.f * 2 }
}
export function probe(): string {
  return JSON.stringify([C.half(), C.g, C.u === undefined, 'u' in C, typeof C.u])
}
