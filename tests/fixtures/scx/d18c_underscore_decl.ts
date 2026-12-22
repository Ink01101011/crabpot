// a hole in an array pattern declaration and a for-of head next to a binding named _
export function probe(): string {
  let _: any = "keep";
  const [p, , q] = [1, 2, 3];
  const out = [_, p, q];
  for (const [m, , n] of [[4, 5, 6]]) out.push(m, n, _);
  return out.join(",");
}
