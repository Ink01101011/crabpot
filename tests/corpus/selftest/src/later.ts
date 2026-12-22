// J105-AS1: async exports for the harness's self-test (both drivers await a case marked "async").
export async function twiceLater(n: number): Promise<number> {
  await null;
  return n * 2;
}

export async function refuseLater(n: number): Promise<number> {
  await null;
  throw new RangeError(`no ${n}`);
}
