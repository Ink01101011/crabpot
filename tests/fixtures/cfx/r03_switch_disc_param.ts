// Discriminant a parameter that a closure in a case test writes.
function run(n: number): string {
  const r: string[] = [];
  const f = (): number => { n = 5; return 7; };
  switch (n) {
    case f():
      r.push("seven");
      break;
    case 5:
      r.push("five");
    default:
      r.push("d");
      break;
    case 0:
      r.push("zero");
  }
  return r.join(",");
}
export function probe(): string {
  return run(0) + "|" + run(5) + "|" + run(1);
}
