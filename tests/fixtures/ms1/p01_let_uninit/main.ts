// A module-level `let x;` is undefined until assigned; a module function assigns it.
let registry: Map<string, number> | undefined;
let count: number;
const seen: string[] = [];
seen.push(typeof registry, String(registry === undefined), typeof count);

function getRegistry(): Map<string, number> {
  if (registry === undefined) {
    registry = new Map();
    registry.set("a", 1);
  }
  return registry;
}

export function probe(): string {
  const r1 = getRegistry();
  const r2 = getRegistry();
  count = r1.size + 1;
  return JSON.stringify([seen, r1 === r2, r2.get("a"), count, typeof registry]);
}
