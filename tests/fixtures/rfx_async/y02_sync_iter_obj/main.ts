export async function probe(): Promise<string> {
  const log: string[] = [];
  let i = 0;
  const src = {
    [Symbol.iterator]() {
      log.push("open");
      return {
        next(): IteratorResult<unknown> {
          i += 1;
          log.push("next " + i);
          return i > 3 ? { value: undefined, done: true } : { value: i === 2 ? Promise.resolve("p") : i, done: false };
        },
      };
    },
  };
  for await (const v of src as any) log.push("v " + v);
  return log.join(",");
}
