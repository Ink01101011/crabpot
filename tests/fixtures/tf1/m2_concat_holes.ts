// J105-TF1X (M2): concat keeps the holes of each spread array, at their new indices.
function show(v: any): string {
  if (v === undefined) return "undefined";
  if (Array.isArray(v)) { let s = "["; for (let i = 0; i < v.length; i++) { if (i > 0) s += ","; s += (i in v) ? show(v[i]) : "<hole>"; } return s + "](" + v.length + ")"; }
  return typeof v + ":" + JSON.stringify(v);
}
export function probe(): string {
  const a: any = new Array(2); a[1] = "x";
  const b: any = new Array(3); b[0] = 1;
  const full: any = new Array(1); full[0] = 0;
  const grown: any = new Array(2); grown.push(9);
  const r = [1].concat(a, 2, b, [undefined]);
  const out: string[] = [
    show(r), String(Object.keys(r)), String(0 in r), String(1 in r), String(r.length),
    show(a.concat()), show(a.concat(a)), show(full.concat(a)), show(grown.concat([5])),
    show([].concat(new Array(2) as any)), r.join("-"), JSON.stringify(r),
    String(r.filter((x: any) => x === undefined).length), String(r.includes(undefined)),
  ];
  r[1] = "w"; r[5] = "y"; r[6] = "z";
  out.push(show(r), String(r.map((x: any) => x).length));
  return out.join(" | ");
}
