export async function probe() {
  const a = await 5;
  const b = await { v: 1 };
  const c = await { then: 3 };
  const d = await [1, 2];
  return JSON.stringify([a, b, c, d]);
}
