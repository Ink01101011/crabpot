// J105-SCX: typeof of a name whose only bindings are blocks out of reach (an unresolvable reference).
export function probe(): string {
  const r: string[] = [];
  { let zork = 1; r.push(typeof zork); }
  r.push(typeof zork);
  if (typeof zork === "undefined") r.push("u");
  for (const blip of [1]) { r.push(typeof blip); }
  const f = () => typeof blip;
  r.push(f());
  return r.join(",");
}
