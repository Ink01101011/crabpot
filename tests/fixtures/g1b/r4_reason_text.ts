export function probe(): string {
  const r: any = AbortSignal.abort().reason;
  return [String(r), Object.prototype.toString.call(r), JSON.stringify(r), Object.keys(r).length, r.toString()].join(' | ');
}
