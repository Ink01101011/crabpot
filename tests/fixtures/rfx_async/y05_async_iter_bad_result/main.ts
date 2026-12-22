export async function probe(): Promise<string> {
  const src = { [Symbol.asyncIterator]() { return 5; } };
  try {
    for await (const v of src as any) return "got " + v;
    return "none";
  } catch (e) {
    return (e as Error).constructor.name + ": " + (e as Error).message;
  }
}
