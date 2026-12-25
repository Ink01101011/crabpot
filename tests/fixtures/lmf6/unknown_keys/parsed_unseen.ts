// A text the compiler does not see may name a method of `Object.prototype`: the parsed value is no function.
function t(f: () => any): any {
  try {
    const r = f();
    return [typeof r, r + '!'];
  } catch (e: any) {
    return [e.name, e.message];
  }
}
function ask(text: string): any {
  const o: any = JSON.parse(text);
  return [t(() => o.hasOwnProperty('a')), t(() => o.toString(16)), t(() => o.propertyIsEnumerable('a')), t(() => o.b.hasOwnProperty('c'))];
}
export function probe(): string {
  const names = ['hasOwnProperty', 'toString', 'propertyIsEnumerable'];
  return JSON.stringify([ask('{"a": 1, "b": {}}'), names.map((n) => ask('{"a": 1, "' + n + '": 7, "b": {"' + n + '": null}}')).map((r) => JSON.stringify(r)), ask('[1, 2]')[0], ask('255')[1]]);
}
