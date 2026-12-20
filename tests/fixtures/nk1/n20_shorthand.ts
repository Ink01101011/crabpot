// Object shorthand and spread keep the JS name as the key, also for a local that gets an alias.
export function probe(): string {
  const ﬁx = 1;
  const fix = 2;
  const o = { ﬁx, fix };
  const keys = Object.keys(o);
  return JSON.stringify([o, keys, o.ﬁx + o.fix]);
}
