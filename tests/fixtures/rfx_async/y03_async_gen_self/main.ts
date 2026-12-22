async function* gen(): AsyncGenerator<number> {
  yield 1;
  yield 2;
}
export async function probe(): Promise<string> {
  const g = gen();
  const same = g[Symbol.asyncIterator]() === g;
  const out: number[] = [];
  for await (const v of g[Symbol.asyncIterator]()) out.push(v);
  return [same, typeof g[Symbol.asyncIterator], out.join("+")].join(" ");
}
