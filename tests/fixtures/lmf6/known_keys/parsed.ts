// The keys of a text given to `JSON.parse` are an object's own: its `toString` is what the text says, no function.
function t(f: () => any): any {
  try {
    const r = f();
    return [typeof r, r === true, r + '!'];
  } catch (e: any) {
    return [e.name, e.message];
  }
}
export function probe(): string {
  const o: any = JSON.parse('{"a": 1, "in": [{"hasOwnProperty": 2, "deep": {"toString": "x"}}], "propertyIsEnumerable": null}');
  const inner = o.in[0];
  let i = 0;
  return JSON.stringify([
    t(() => o.hasOwnProperty('a')), t(() => o.hasOwnProperty('b')), t(() => inner.hasOwnProperty(i++)), i,
    t(() => inner.deep.toString(16)), t(() => o.propertyIsEnumerable('a')), t(() => inner.deep.hasOwnProperty('toString')),
  ]);
}
