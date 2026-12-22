// J105-EX1 neighbours: a default that reads its own target reads the value it had before the
// assignment (`{ a = a }`, `[b = b]`); a nested closure's binding is written (`nonlocal`).
export function probe(): string {
  let a: any = "oldA";
  let b: any = "oldB";
  ({ a = a } = {});
  [b = b + "!"] = [];
  let n: any = 0;
  const bump = (o: any) => {
    ({ n = n + 1 } = o);
    return n;
  };
  const r = [bump({}), bump({ n: 10 }), bump({ n: undefined })];
  return [a, b, r.join("/"), n].join(",");
}
