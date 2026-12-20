function once(): RegExp {
  return /a/g;
}

function counter(s: string): number {
  const r = /a/g;
  r.test(s);
  return r.lastIndex;
}

function sticky(s: string): boolean {
  return /a/y.test(s);
}

function loop(): unknown {
  const out: unknown[] = [];
  const seen: RegExp[] = [];
  for (let i = 0; i < 3; i++) {
    const r = /(?<x>a)/gd;
    const m = r.exec("aa");
    out.push([m === null ? null : m.index, r.lastIndex]);
    seen.push(r);
  }
  out.push(seen[0] === seen[1], seen[1] === seen[2], seen[0] === seen[0]);
  return out;
}

function shared(): unknown {
  const a = /x/u;
  const b = /x/u;
  const f = (): RegExp => /x/u;
  return [a === b, f() === f(), a === a, f() !== a];
}

function advance(): unknown {
  const r = once();
  const first = r.test("aaa");
  const mid = r.lastIndex;
  const fresh = once();
  return [first, mid, fresh.lastIndex, fresh === r, once() === once(), r.test("aaa"), r.lastIndex];
}

function writeThenFresh(): unknown {
  const out: unknown[] = [];
  for (let i = 0; i < 3; i++) {
    const r = /a/y;
    out.push(r.lastIndex);
    r.lastIndex = 1 + i;
    out.push(r.test("baaa"), r.lastIndex);
  }
  return out;
}

function closure(): unknown {
  const make = (): (() => boolean) => {
    const r = /a/gu;
    return () => r.test("aa");
  };
  const f = make();
  const g = make();
  return [f(), f(), f(), g(), g()];
}

export function probe(): string {
  return JSON.stringify([
    counter("aaa"),
    counter("aaa"),
    [sticky("a"), sticky("a"), sticky("a")],
    loop(),
    shared(),
    advance(),
    writeThenFresh(),
    closure(),
  ]);
}
