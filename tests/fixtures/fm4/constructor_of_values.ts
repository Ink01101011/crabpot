class K { v = 1; }
export function probe(): string {
  const k = new K();
  return [[].constructor === Array, ({}).constructor === Object, new Date(0).constructor === Date,
    /a/.constructor === RegExp, k.constructor === K, new Map().constructor === Map, new Set([1]).constructor === Set,
    ({}).constructor === Array, [].constructor === Object].join(',');
}
