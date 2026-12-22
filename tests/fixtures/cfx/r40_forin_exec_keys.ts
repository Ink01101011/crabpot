// Object.keys and for-in of a RegExp match array (index, input, groups are own enumerable keys).
export function probe(): string {
  const m = /a(b)/.exec("xab");
  const r: string[] = [];
  if (m) for (const k in m) r.push(k);
  return r.join(",") + "|" + (m ? Object.keys(m).join(",") : "") + "|" + JSON.stringify(m);
}
