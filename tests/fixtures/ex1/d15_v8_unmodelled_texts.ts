// J105-EXX: a nested pattern's TypeError V8 words with a source text the subset does not print
// (`get(...)`; also `(o.p ?? box)` and an array literal `[null]`, recorded in the `.node.txt`
// beside this file): a run-time refusal (LOUD), never a wrong sentence.
function get(): any {
  return box;
}
const box: any = { a: null };
export function probe(): string {
  let b: any;
  const k = "x";
  ({ a: { [k]: b } } = get());
  return String(b);
}
