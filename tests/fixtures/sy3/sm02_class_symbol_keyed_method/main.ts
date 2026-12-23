const tag = Symbol('tag');
class K {
  [tag](): string { return 'tagged'; }
  get [Symbol.toStringTag](): string { return 'Kay'; }
  plain = 1;
}
export function probe(): string {
  const k: any = new K();
  return JSON.stringify([k[tag](), Object.prototype.toString.call(k), Object.keys(k), String(k)]);
}
