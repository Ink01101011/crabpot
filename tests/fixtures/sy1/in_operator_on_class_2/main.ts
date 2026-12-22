class C { declare static s: number; static t = 1 }
export function probe(): string {
  return JSON.stringify(['s' in C, 't' in C, (C as any).s === undefined])
}
