export async function probe(): Promise<string> {
  const log: string[] = [];
  let i = 0;
  const src = {
    [Symbol.asyncIterator]() {
      log.push("open");
      return {
        next(): Promise<IteratorResult<number>> {
          i += 1;
          log.push("next " + i);
          return Promise.resolve(i > 2 ? { value: 0, done: true } : { value: i * 10, done: false });
        },
      };
    },
  };
  for await (const v of src) log.push("v " + v);
  return log.join(",");
}
