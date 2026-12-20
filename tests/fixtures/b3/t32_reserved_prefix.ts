// J105-MA2 (C09): source names with the compiler's reserved `_js` prefix (in any case) are
// compiled under a spelling of their own, so they never meet a runtime or compiler name.

const _JS_LIMIT = 3;
const _jsTable = { a: 1 };

export function _jsHelper(_jsArg: number): number {
  return _jsArg * _JS_LIMIT;
}

export function probe(): string {
  const _js_fn0 = (n: number): number => n + 1;
  const _js_x = [1, 2, 3].map((v) => v * 2);
  const _js_str = "str";
  let _jsCount = 0;
  for (const _js_item0 of _js_x) _jsCount += _js_item0;
  const fs: Array<() => number> = [];
  fs.push(() => _js_fn0(_jsCount));
  return JSON.stringify([_jsHelper(2), _js_fn0(1), _js_x, _js_str.length, _jsCount, fs[0 + 0] === undefined, _jsTable.a]);
}
