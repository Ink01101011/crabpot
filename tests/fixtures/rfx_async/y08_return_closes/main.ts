export async function probe(): Promise<string> {
  const log: string[] = [];
  let i = 0;
  const src = {
    [Symbol.asyncIterator]() {
      return {
        next() { i += 1; return Promise.resolve({ value: i, done: false }); },
        return() { log.push("return"); return Promise.resolve({ value: undefined, done: true }); },
      };
    },
  };
  for await (const v of src) { log.push("v " + v); if (v === 2) break; }
  return log.join(",");
}
