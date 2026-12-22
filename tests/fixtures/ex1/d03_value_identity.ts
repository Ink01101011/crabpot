// J105-EX1 row 3: a destructuring assignment used as a value is its right side, the same object.
export function probe(): string {
  let a: any;
  let b: any;
  const src = { a: 1, b: 2 };
  const r = ({ a, b } = src);
  const arr = [3, 4];
  const r2 = ([a, b] = arr);
  const log: string[] = [];
  const f = (x: any) => log.push(JSON.stringify(x));
  f(({ a } = { a: 9 } as any));
  return [r === src, r2 === arr, a, b, log.join("")].join(",");
}
