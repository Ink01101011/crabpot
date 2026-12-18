export function probe(): string {
  const out: unknown[] = [];
  let n = 0;
  let s = "";
  let l: number[] = [];
  let m = new Map<number, number>();
  let o = { a: 1 };
  let c = 0;
  out.push((n = n + 1) + (n = n + 1), (n = n + 1) < (n = n + 1), (n = n + 7) % 4, (n = n + 1) / 2);
  out.push((s = "abc").toUpperCase(), (s = "xyz")[1], (s = "q").length, (s = "é") + (s = "z"), !(s = ""), typeof (s = "t"));
  out.push((l = [5, 6])[0], (l = [7, 8, 9]).length, (l = [1, 2]).indexOf(2), (l = [3, 4]).slice(1), (l = [9, 8]).join("-"));
  out.push((m = new Map([[1, 2]])).get(1), (m = new Map()).set(3, 4).size);
  out.push((o = { a: 5 }).a, (o = { a: 6 }).a + (o = { a: 7 }).a);
  out.push(`${(c = c + 1)}${(c = c + 1)}${c}`);
  out.push(Math.max((c = 1), (c = 5)), String((c = 9)), Number((s = "12")), (c = 3) === 3, [(c = 1)].length);
  out.push((c = 3) > 2 ? (c = 10) : (c = 20), c, (c = c + 1) * (c = c + 1));
  return JSON.stringify(out);
}
