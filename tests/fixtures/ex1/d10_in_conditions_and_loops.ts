// J105-EX1 row 3: a destructuring assignment as a value in a condition, on the right of `&&`, and
// inside a loop; a short circuit makes none.
export function probe(): string {
  const rows: any[] = [{ k: "a", v: 1 }, { k: "b", v: 0 }, { k: "c", v: 3 }];
  let k: any;
  let v: any;
  const out: string[] = [];
  for (let i = 0; i < rows.length; i++) {
    if (({ k, v } = rows[i]).v > 0) out.push(k + v);
  }
  const ok: any = 0;
  let z: any = "z";
  const r = ok && ({ z } = { z: "changed" });
  out.push(String(r), z);
  return out.join(",");
}
