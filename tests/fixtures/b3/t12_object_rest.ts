interface Item {
  id: string;
  stage: string;
  estimate?: number;
  role?: string;
}

function strip(item: Item): Omit<Item, "estimate"> {
  const { estimate: _drop, ...rest } = item;
  return rest;
}

export function probe(): string {
  const a: Item = { id: "a", stage: "s1", estimate: 3, role: "dev" };
  const { stage: _s, role: _r, ...noRole } = a;
  const { ...copy } = a;
  const r = strip(a);
  return JSON.stringify([r, noRole, copy, copy === a, Object.keys(r), strip({ id: "b", stage: "s2" })]);
}
