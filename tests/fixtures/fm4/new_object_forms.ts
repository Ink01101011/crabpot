export function probe(): string {
  const o = { a: 1 };
  return [JSON.stringify(new Object()), new Object(o) === o, Object(null) instanceof Object, JSON.stringify(Object(undefined))].join(',');
}
