// J105-EXX (EXR B2): a hole in an array pattern never writes a binding the source names `_`:
// the statement form, the value form, and a for-of head. The declaration form (SC's path) is
// `x08_underscore_declaration`. Each answer is Node v26.13.0's.
let _m = "module";
export function probe(): string {
  let _ = "keep";
  let a: any;
  let b: any;
  [a, , b] = [1, 2, 3];
  const v = ([, a] = [4, 5]);
  [, , a] = ["x", "y", "z"];
  let seen = "";
  for (const [, d] of [[8, 9]]) {
    seen += d;
  }
  return [_, a, b, v.length, seen, _m].join(",");
}
