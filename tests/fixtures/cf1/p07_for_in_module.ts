// J105-CF1: a module-level for-in writes module state.
const table: Record<string, number> = { one: 1, two: 2, "3": 3 };
let total = 0;
let names = "";
for (const k in table) {
  total += table[k];
  names += k;
}

export function probe(): string {
  return JSON.stringify([total, names]);
}
