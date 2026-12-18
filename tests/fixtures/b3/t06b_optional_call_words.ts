interface A {
  z?: () => number;
}
interface B {
  a?: A;
  z?: () => number;
  w: Record<string, () => number>;
  list: Array<() => number>;
}

const calls: string[] = [];

function arg(tag: string): number {
  calls.push(tag);
  return 1;
}

function words(run: () => unknown): string {
  try {
    return String(run());
  } catch (e) {
    return e instanceof TypeError ? e.message : "?";
  }
}

function make(): () => number {
  return 5 as unknown as () => number;
}

export function probe(): string {
  const f = 5 as unknown as () => number;
  const o = { a: { z: 5 }, z: 5, w: { k: 7 }, list: [1] } as unknown as B;
  const n = undefined as B | undefined;
  const k = "z";
  const out: unknown[] = [];
  out.push(words(() => f?.(arg("f"))));
  out.push(words(() => o.z?.(arg("a"))));
  out.push(words(() => o?.z?.(arg("b"))));
  out.push(words(() => o.a?.z?.(arg("c"))));
  out.push(words(() => o?.a?.z?.(arg("d"))));
  out.push(words(() => o.a?.z?.(arg("d2"))?.toFixed(1)));
  out.push(words(() => o.w["k"]?.(arg("e"))));
  out.push(words(() => o?.w["k"]?.(arg("e2"))));
  out.push(words(() => o.w[k]?.(arg("e3"))));
  out.push(words(() => o.list[0]?.(arg("g"))));
  out.push(words(() => o.list?.[0]?.(arg("g2"))));
  out.push(words(() => make()?.(arg("m"))));
  out.push(words(() => n?.a?.z?.(arg("h"))));
  out.push(words(() => n?.w[k]?.(arg("h2"))));
  out.push(words(() => o.w[k]?.(arg("i"))));
  out.push(calls.splice(0));
  return JSON.stringify(out);
}
