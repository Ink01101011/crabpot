// The discriminant is evaluated once; a case test that writes the discriminant's variable must not change it.
let x = 1;
function bump(): number { x = 2; return 0; }
function pick(): string {
  let out = "";
  switch (x) {
    case bump():
      out += "zero";
    case 2:
      out += "two";
      break;
    default:
      out += "def";
    case 1:
      out += "one";
  }
  return out;
}
export function probe(): string {
  const a = pick();
  x = 1;
  return a + "|" + x;
}
