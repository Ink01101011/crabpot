// J105-OP2: assignment used as a value: `if ((m = re.exec(s)))`, chains through members and
// elements (targets evaluated left to right, written right to left), `out[k] = []` as an argument,
// a compound or plain member assignment inside an expression, and TS's non-null `!` on a target.
const log: string[] = [];

function obj<T>(tag: string, o: T): T {
  log.push("obj " + tag);
  return o;
}

function key(k: string): string {
  log.push("key " + k);
  return k;
}

function val<T>(v: T): T {
  log.push("val");
  return v;
}

function matches(s: string): string[] {
  const re = /(\d+)/g;
  const out: string[] = [];
  let m: RegExpExecArray | null;
  while ((m = re.exec(s))) {
    out.push(m[1] + "@" + m.index);
  }
  return out;
}

function groups(items: { stage: string; n: number }[]): Record<string, number[]> {
  const out: Record<string, number[]> = {};
  for (const st of items) {
    (Object.hasOwn(out, st.stage) ? out[st.stage]! : (out[st.stage] = [])).push(st.n);
  }
  return out;
}

function chains(): string[] {
  log.length = 0;
  const a: Record<string, unknown> = {};
  const b: Record<string, unknown> = {};
  obj("a", a)[key("x")] = obj("b", b)[key("y")] = val(7);
  const t: { open: boolean; glob: boolean } = { open: false, glob: false };
  let local = 0;
  t.open = t.glob = true;
  local = a.z = 3;
  const xs: number[] = [0, 0, 0];
  let i = 0;
  xs[i] = xs[i + 1] = xs[2] = 9;
  return [JSON.stringify(a), JSON.stringify(b), JSON.stringify(t), String(local), JSON.stringify(xs), log.join(",")];
}

function asValues(): string[] {
  log.length = 0;
  const o: Record<string, number> = { n: 1 };
  const got: number[] = [];
  got.push((o.n += 4));
  got.push((o["n"] *= 2));
  got.push((obj("o", o)[key("n")] -= val(3)));
  got.push((o.m = 11));
  const fresh: Record<string, string[]> = {};
  const pushed = (fresh["k"] = []).push("v");
  return [JSON.stringify(got), JSON.stringify(o), String(pushed), JSON.stringify(fresh), log.join(",")];
}

function nonNull(stages: string[], events: string[]): string[] {
  const total: Record<string, number> = {};
  const done: Record<string, number> = {};
  for (const s of stages) {
    total[s] = 0;
    done[s] = 0;
  }
  const counts: number[] = [0, 0, 0];
  for (const e of events) {
    const phase: string | undefined = stages.find((s) => e.startsWith(s));
    if (phase === undefined) {
      continue;
    }
    total[phase!]! += 1;
    if (e.endsWith("!")) {
      done[phase]! += 2;
      done[phase]! -= 1;
    }
    counts[stages.indexOf(phase)]! += 1;
    total[phase]!++;
  }
  return [JSON.stringify(total), JSON.stringify(done), JSON.stringify(counts)];
}

export function probe(): string {
  return JSON.stringify({
    matches: matches("a1 b22 c333"),
    groups: groups([{ stage: "x", n: 1 }, { stage: "y", n: 2 }, { stage: "x", n: 3 }]),
    chains: chains(),
    asValues: asValues(),
    nonNull: nonNull(["plan", "build", "ship"], ["plan-a", "build-b!", "build-c", "ship!", "other"]),
  });
}
