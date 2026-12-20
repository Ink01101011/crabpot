const log: string[] = [];
function t(tag: string, n: number): number {
  log.push(tag);
  return n;
}

interface Box {
  a: { f?: unknown };
  g: () => { f?: unknown };
  items: { f?: unknown }[];
}

function say(f: () => void): string {
  try {
    f();
    return "ok";
  } catch (e) {
    return e instanceof TypeError ? (e as Error).message : "?";
  }
}

export function probe(): string {
  const u: { zz: (n: number) => number } | undefined = undefined;
  const box: Box = { a: {}, g: () => ({}), items: [{}] };
  const mk = (): Box => box;
  const k = 0;
  const out: string[] = [];
  out.push(say(() => (u as unknown as { zz: (n: number) => number }).zz(t("g", 1))));
  out.push(say(() => (mk().a as unknown as { nope: { zz: (n: number) => number } }).nope.zz(t("h", 1))));
  out.push(say(() => (box.a as { f: () => number }).f(t("i", 1))));
  out.push(say(() => (mk() as unknown as { z: () => number }).z()));
  out.push(say(() => (mk().a as unknown as { z: () => number }).z()));
  out.push(say(() => (box.g() as unknown as { z: () => number }).z()));
  out.push(say(() => (box["a"] as unknown as { z: () => number }).z()));
  out.push(say(() => (box.items[0] as unknown as { z: () => number }).z()));
  out.push(say(() => (box.items[k] as unknown as { z: () => number }).z()));
  return JSON.stringify([log, out]);
}
