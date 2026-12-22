export async function probe(): Promise<string> {
  const src = {
    async *[Symbol.asyncIterator]() {
      yield "x";
      yield "y";
    },
  };
  const out: string[] = [];
  for await (const v of src) out.push(v);
  return out.join("+");
}
