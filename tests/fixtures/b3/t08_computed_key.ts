export function probe(): string {
  const id = "item-1";
  const n = 7;
  const items: Record<string, unknown> = { a: 1 };
  const next = { ...items, [id]: { done: true }, [n]: "seven", [`${id}-b`]: 2 };
  const order = { z: 1, [2]: "two", [1.5]: "x", [-0]: "zero" };
  return JSON.stringify([next, Object.keys(order), order]);
}
