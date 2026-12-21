// J105-OP2: ??=, ||= and &&= on locals, members and elements, as statements and as expressions:
// the target read once, the right side evaluated and the target written only when the operator
// takes it; a module-level `let` filled on first use from a function.
const log: string[] = [];

function show(v: unknown): string {
  if (typeof v === "number" && v === 0 && 1 / v < 0) {
    return "-0";
  }
  if (typeof v === "number" && v !== v) {
    return "NaN";
  }
  return typeof v + ":" + String(v);
}

function rhs(tag: string): string {
  log.push("rhs " + tag);
  return tag;
}

function obj<T>(o: T): T {
  log.push("obj");
  return o;
}

function key(k: string): string {
  log.push("key " + k);
  return k;
}

let made: number[] | undefined;
let builds = 0;
const cached = (): number[] => (made ??= [(builds += 1), 2]);

function statements(values: unknown[]): string[] {
  const out: string[] = [];
  for (const start of values) {
    let a: unknown = start;
    a ??= rhs("a");
    let b: unknown = start;
    b ||= rhs("b");
    let c: unknown = start;
    c &&= rhs("c");
    out.push([show(a), show(b), show(c)].join(" "));
  }
  return out;
}

function expressions(values: unknown[]): string[] {
  const out: string[] = [];
  for (const start of values) {
    let a: unknown = start;
    let b: unknown = start;
    let c: unknown = start;
    const r = [show((a ??= rhs("A"))), show((b ||= rhs("B"))), show((c &&= rhs("C")))];
    out.push(r.join(" ") + " | " + [show(a), show(b), show(c)].join(" "));
  }
  return out;
}

function members(): string[] {
  const o: Record<string, unknown> = { zero: 0, empty: "", no: false, nul: null, nan: NaN, one: 1 };
  o.zero ??= rhs("zero");
  o.empty ||= rhs("empty");
  o.no &&= rhs("no");
  o.nul ??= rhs("nul");
  o.nan ||= rhs("nan");
  o.one &&= rhs("one");
  o.missing ??= rhs("missing");
  obj(o)[key("zero")] ||= rhs("zero2");
  obj(o)[key("one")] ??= rhs("never");
  const xs: unknown[] = [undefined, 0, 5];
  xs[0] ??= rhs("x0");
  xs[1] &&= rhs("x1");
  xs[2] &&= rhs("x2");
  const got = [
    show((o.fresh ??= rhs("fresh"))),
    show((o.fresh ??= rhs("again"))),
    show((obj(o)[key("empty")] &&= rhs("e2"))),
    show((obj(xs)[0] ||= rhs("x0b"))),
  ];
  return [JSON.stringify(o), JSON.stringify(xs), got.join(" "), log.join(",")];
}

function frozen(): string[] {
  const out: string[] = [];
  const f = Object.freeze({ k: 1, n: null as number | null });
  try {
    f.k ??= 2;
    out.push("kept " + f.k);
    f.k ||= 3;
    out.push("kept " + f.k);
  } catch (err) {
    out.push("threw " + String(err));
  }
  try {
    f.n ??= 4;
    out.push("wrote");
  } catch (err) {
    out.push("threw " + (err instanceof TypeError));
  }
  return out;
}

export function probe(): string {
  log.length = 0;
  const values: unknown[] = [0, "", false, null, undefined, NaN, -0, 1, "s", true];
  const st = statements(values);
  const stLog = log.join(",");
  log.length = 0;
  const ex = expressions(values);
  const exLog = log.join(",");
  log.length = 0;
  const first = cached();
  const second = cached();
  return JSON.stringify({
    st,
    stLog,
    ex,
    exLog,
    members: members(),
    cached: [first === second, builds, JSON.stringify(first)],
    frozen: frozen(),
  });
}
