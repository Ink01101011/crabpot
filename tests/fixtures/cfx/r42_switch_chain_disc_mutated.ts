// The if-chain form (every clause ends in break, default last): a case test writes the discriminant's variable.
let x = 1;
function bump(): number { x = 2; return 0; }
function pick(): string {
  switch (x) {
    case bump():
      return "zero";
    case 2:
      return "two";
    case 1:
      return "one";
    default:
      return "def";
  }
}
export function probe(): string {
  const a = pick();
  x = 1;
  return a + "|" + x;
}
