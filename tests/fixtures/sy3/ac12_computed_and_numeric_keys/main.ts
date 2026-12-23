export function probe(): string {
  const k = 'dyn';
  const o: any = { get [k]() { return 'd'; }, get 2() { return 'two'; }, get 'q-r'() { return 'qr'; }, 1: 'one' };
  return JSON.stringify([Object.keys(o), o.dyn, o[2], o['q-r'], o]);
}
