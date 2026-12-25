const ap = async (x: any) => x; const { a, n: [b = 2] } = await ap({ a: 1, n: [] }); let [c = 3, d] = await ap([undefined, 4]);
export function probe() { c++; return JSON.stringify([a, b, c, d]); }
