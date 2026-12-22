// J105-EXX (EXR B2, SC's path): a hole in a declaration's array pattern never writes a binding
// the source names `_`. The lowering is SC's (SCX takes the same reserved `_js_hole`); the test
// `declaration_hole_keeps_underscore` is ignored on this branch until SCX merges.
export function probe(): string {
  let _ = "keep";
  const [, c] = [6, 7];
  const [d, , e] = [1, 2, 3];
  return [_, c, d, e].join(",");
}
