export function probe(): string {
  const S: unknown = String;
  return [S == String, Object.is(Map, Map), (S as unknown) === Number, String != Number].join(',');
}
