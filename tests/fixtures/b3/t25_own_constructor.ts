class C {
  n = 1;
}

class E extends Error {}

export function probe(): string {
  const a: Record<string, unknown> = { constructor: 5, other: 1 };
  const b = { constructor: "tag" };
  const c: Record<string, unknown> = { constructor: { name: "Custom" } };
  const d = { x: 1 };
  const e: Record<string, unknown> = { constructor: null };
  const f: Record<string, unknown> = {};
  f["constructor"] = [1, 2];
  const out: unknown[] = [
    a.constructor,
    b.constructor,
    c.constructor,
    (c.constructor as { name: string }).name,
    d.constructor.name,
    e.constructor,
    f.constructor,
    [1].constructor.name,
    "s".constructor.name,
    new C().constructor === C,
    new E().constructor === E,
    new E().constructor === C,
    new E().constructor.name,
  ];
  return JSON.stringify(out);
}

export function bareObjectConstructor(): string {
  const d = { x: 1 };
  return JSON.stringify(typeof d.constructor);
}
