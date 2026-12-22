// J105-TF1X (B1): a holey array `[<hole>, 5, <hole>]` given the list fact by element fact, read by
// each inline list sink. Generated; the Node answer per function is in the .node.txt beside it.
function show(v: any): string {
  if (v === undefined) return "undefined";
  if (Array.isArray(v)) { let s = "["; for (let i = 0; i < v.length; i++) { if (i > 0) s += ","; s += (i in v) ? show(v[i]) : "<hole>"; } return s + "](" + v.length + ")"; }
  return typeof v + ":" + JSON.stringify(v);
}
function args3(p: any, q: any, r: any): string { return String(p) + "," + String(q) + "," + String(r); }
function destructured(xs: any[]): string { const [p, q] = xs; return String(p) + "," + String(q); }
function counted(xs: any[]): string { let n = 0; let u = 0; for (const x of xs) { n++; if (x === undefined) u++; } return n + "/" + u; }
export function sink_every(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return String(a.every((x: any) => x !== undefined));
  }
  return "no";
}
export function sink_some(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return String(a.some((x: any) => x === undefined));
  }
  return "no";
}
export function sink_filter(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return String(a.filter((x: any) => x === undefined).length);
  }
  return "no";
}
export function sink_map(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return show(a.map((x: any) => x));
  }
  return "no";
}
export function sink_length(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return String(a.length);
  }
  return "no";
}
export function sink_index(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return String(a[0]) + "," + String(a[1]);
  }
  return "no";
}
export function sink_spread(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return show([...a]);
  }
  return "no";
}
export function sink_args(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return args3(...a);
  }
  return "no";
}
export function sink_destructure(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return destructured(a);
  }
  return "no";
}
export function sink_forof(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return counted(a);
  }
  return "no";
}
export function sink_includes(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return a.includes("z") + "," + a.includes(undefined);
  }
  return "no";
}
export function sink_join(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return a.join("-");
  }
  return "no";
}
export function sink_in(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return (0 in a) + "," + (1 in a);
  }
  return "no";
}
export function sink_slice(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return show(a.slice(0));
  }
  return "no";
}
export function sink_concat(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return show(a.concat([7]));
  }
  return "no";
}
export function sink_push(): string {
  const h: any = new Array(3); h[1] = 5;
  if (Array.isArray(h)) {
    const rows = [h];
    for (const a of rows) return String(a.push(8)) + show(a);
  }
  return "no";
}
