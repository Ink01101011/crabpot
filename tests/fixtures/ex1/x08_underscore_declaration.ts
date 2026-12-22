// J105-EXX (EXR B2, SC's path): a hole in a declaration's array pattern never writes a binding
// the source names `_`. The lowering is SC's (SCX writes the same reserved `_js_hole`).
export function probe(): string {
  let _ = "keep";
  const [, c] = [6, 7];
  const [d, , e] = [1, 2, 3];
  return [_, c, d, e].join(",");
}
