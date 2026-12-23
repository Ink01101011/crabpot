export function probe(): string {
  let n = 1;
  class Reader {
    read(): number {
      return n;
    }
  }
  const r = new Reader();
  const first = r.read();
  n = 5;
  const second = r.read();
  n += 10;
  return `${first} ${second} ${new Reader().read()}`;
}
