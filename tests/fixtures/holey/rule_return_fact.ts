// J105-TF1X (B1): a holey array `[<hole>, 5, <hole>]` given the list fact by return fact, read by
// each inline list sink. Generated; the Node answer per function is in the .node.txt beside it.
function show(v: any): string {
  if (v === undefined) return "undefined";
  if (Array.isArray(v)) { let s = "["; for (let i = 0; i < v.length; i++) { if (i > 0) s += ","; s += (i in v) ? show(v[i]) : "<hole>"; } return s + "](" + v.length + ")"; }
  return typeof v + ":" + JSON.stringify(v);
}
function args3(p: any, q: any, r: any): string { return String(p) + "," + String(q) + "," + String(r); }
function destructured(xs: any[]): string { const [p, q] = xs; return String(p) + "," + String(q); }
function counted(xs: any[]): string { let n = 0; let u = 0; for (const x of xs) { n++; if (x === undefined) u++; } return n + "/" + u; }
function made(): any {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return h;
  return [0];
}
export function sink_every(): string {
  const a = made();
  return String(a.every((x: any) => x !== undefined));
}
export function sink_some(): string {
  const a = made();
  return String(a.some((x: any) => x === undefined));
}
export function sink_filter(): string {
  const a = made();
  return String(a.filter((x: any) => x === undefined).length);
}
export function sink_map(): string {
  const a = made();
  return show(a.map((x: any) => x));
}
export function sink_length(): string {
  const a = made();
  return String(a.length);
}
export function sink_index(): string {
  const a = made();
  return String(a[0]) + "," + String(a[1]);
}
export function sink_spread(): string {
  const a = made();
  return show([...a]);
}
export function sink_args(): string {
  const a = made();
  return args3(...a);
}
export function sink_destructure(): string {
  const a = made();
  return destructured(a);
}
export function sink_forof(): string {
  const a = made();
  return counted(a);
}
export function sink_includes(): string {
  const a = made();
  return a.includes("z") + "," + a.includes(undefined);
}
export function sink_join(): string {
  const a = made();
  return a.join("-");
}
export function sink_in(): string {
  const a = made();
  return (0 in a) + "," + (1 in a);
}
export function sink_slice(): string {
  const a = made();
  return show(a.slice(0));
}
export function sink_concat(): string {
  const a = made();
  return show(a.concat([7]));
}
export function sink_push(): string {
  const a = made();
  return String(a.push(8)) + show(a);
}
