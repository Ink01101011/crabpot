export function probe(): string {
  const o: any = { get x() { return 1; }, set x(v: any) {}, y: 2 };
  const d = Object.getOwnPropertyDescriptor(o, 'x')!;
  const e = Object.getOwnPropertyDescriptor(o, 'y')!;
  return JSON.stringify([typeof d.get, typeof d.set, d.enumerable, d.configurable, 'value' in d, e.value, e.writable]);
}
