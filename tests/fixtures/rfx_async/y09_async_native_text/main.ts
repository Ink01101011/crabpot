async function* agen(): AsyncGenerator<number> {
  yield 1;
}
export async function probe(): Promise<string> {
  const a = agen()[Symbol.asyncIterator];
  return [String(a), a.name, a.length, typeof a].join(" | ");
}
