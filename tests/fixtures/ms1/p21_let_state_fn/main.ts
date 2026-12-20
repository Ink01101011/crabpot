// Module `let x;` (undefined until assigned) written by module functions and closures; module state.
let registry: Map<string, number> | undefined;
let count: number;
let label = "start";

function getRegistry(): Map<string, number> {
  if (registry === undefined) {
    registry = new Map();
    registry.set("a", 1);
  }
  return registry;
}

function kinds(): string[] {
  return [typeof registry, String(registry === undefined), typeof count, label];
}

export function probe(): string {
  const before = kinds();
  const r1 = getRegistry();
  const r2 = getRegistry();
  count = r1.size + 1;
  [1, 2].forEach((n) => {
    label = label + n;
  });
  return JSON.stringify([before, r1 === r2, r2.get("a"), count, kinds()]);
}
