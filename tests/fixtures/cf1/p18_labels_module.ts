// J105-CF1: labelled loops and blocks at module level write module state.
let hits = 0;
let trace = "";
rows: for (let r = 0; r < 3; r++) {
  for (let c = 0; c < 3; c++) {
    if (c > r) continue rows;
    if (r === 2 && c === 1) break rows;
    hits += 1;
    trace += `${r}${c} `;
  }
}
done: {
  if (hits > 2) break done;
  trace += "small";
}

export function probe(): string {
  return JSON.stringify([hits, trace]);
}
