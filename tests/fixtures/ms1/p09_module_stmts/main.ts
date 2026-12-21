// Module-level if / C-style for / for-of / try / expression statements write module state in order.
const table: number[] = [];
let total = 0;
let mode = "unset";
const steps: string[] = [];

for (let i = 0; i < 4; ++i) {
  table.push(i * i);
}
for (const n of table) {
  total += n;
}
if (total > 10) {
  mode = "big";
} else {
  mode = "small";
}
try {
  steps.push(describe());
  JSON.parse("{");
} catch (e) {
  steps.push("caught " + (e as Error).name);
}
steps.push(mode);
table.push(-1);

function describe(): string {
  return "total=" + total + " mode=" + mode;
}

export function probe(): string {
  return JSON.stringify([table, total, mode, steps]);
}
