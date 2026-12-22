class K {}
export function probe(): string {
  const f = function () { return 1; };
  return [f instanceof Function, K instanceof Function, K instanceof Object, Math.max instanceof Function, Map instanceof Function,
    Map instanceof Object, (new K()) instanceof Function].join(',');
}
