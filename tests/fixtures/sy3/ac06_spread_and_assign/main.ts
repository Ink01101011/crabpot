export function probe(): string {
  let calls = 0;
  const o: any = { get x() { calls++; return calls * 10; }, y: 1 };
  const s = { ...o };
  const t = Object.assign({}, o);
  const keys = Object.entries(o);
  return JSON.stringify([s, t, keys, calls, Object.getOwnPropertyDescriptor(s, 'x')!.value]);
}
