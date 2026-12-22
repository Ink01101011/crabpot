export function probe(): string {
  const u: unknown = undefined;
  const n: unknown = null;
  return ['s' instanceof String, [] instanceof Object, n instanceof Object, u instanceof Object,
    (5 as unknown) instanceof Number, (true as unknown) instanceof Boolean, ({}) instanceof Array].join(',');
}
