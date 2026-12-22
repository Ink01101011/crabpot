// J105-TF1X (B1): a holey array `[<hole>, 5, <hole>]` given the list fact by param fact, read by
// each inline list sink. Generated; the Node answer per function is in the .node.txt beside it.
function show(v: any): string {
  if (v === undefined) return "undefined";
  if (Array.isArray(v)) { let s = "["; for (let i = 0; i < v.length; i++) { if (i > 0) s += ","; s += (i in v) ? show(v[i]) : "<hole>"; } return s + "](" + v.length + ")"; }
  return typeof v + ":" + JSON.stringify(v);
}
function args3(p: any, q: any, r: any): string { return String(p) + "," + String(q) + "," + String(r); }
function destructured(xs: any[]): string { const [p, q] = xs; return String(p) + "," + String(q); }
function counted(xs: any[]): string { let n = 0; let u = 0; for (const x of xs) { n++; if (x === undefined) u++; } return n + "/" + u; }
function every_of(a: any[]): string {
  return String(a.every((x: any) => x !== undefined));
}
export function sink_every(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return every_of(h);
  return "no";
}
function some_of(a: any[]): string {
  return String(a.some((x: any) => x === undefined));
}
export function sink_some(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return some_of(h);
  return "no";
}
function filter_of(a: any[]): string {
  return String(a.filter((x: any) => x === undefined).length);
}
export function sink_filter(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return filter_of(h);
  return "no";
}
function map_of(a: any[]): string {
  return show(a.map((x: any) => x));
}
export function sink_map(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return map_of(h);
  return "no";
}
function length_of(a: any[]): string {
  return String(a.length);
}
export function sink_length(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return length_of(h);
  return "no";
}
function index_of(a: any[]): string {
  return String(a[0]) + "," + String(a[1]);
}
export function sink_index(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return index_of(h);
  return "no";
}
function spread_of(a: any[]): string {
  return show([...a]);
}
export function sink_spread(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return spread_of(h);
  return "no";
}
function args_of(a: any[]): string {
  return args3(...a);
}
export function sink_args(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return args_of(h);
  return "no";
}
function destructure_of(a: any[]): string {
  return destructured(a);
}
export function sink_destructure(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return destructure_of(h);
  return "no";
}
function forof_of(a: any[]): string {
  return counted(a);
}
export function sink_forof(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return forof_of(h);
  return "no";
}
function includes_of(a: any[]): string {
  return a.includes("z") + "," + a.includes(undefined);
}
export function sink_includes(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return includes_of(h);
  return "no";
}
function join_of(a: any[]): string {
  return a.join("-");
}
export function sink_join(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return join_of(h);
  return "no";
}
function in_of(a: any[]): string {
  return (0 in a) + "," + (1 in a);
}
export function sink_in(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return in_of(h);
  return "no";
}
function slice_of(a: any[]): string {
  return show(a.slice(0));
}
export function sink_slice(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return slice_of(h);
  return "no";
}
function concat_of(a: any[]): string {
  return show(a.concat([7]));
}
export function sink_concat(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return concat_of(h);
  return "no";
}
function push_of(a: any[]): string {
  return String(a.push(8)) + show(a);
}
export function sink_push(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) return push_of(h);
  return "no";
}
