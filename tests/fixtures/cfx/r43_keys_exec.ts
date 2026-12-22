// Object.keys of a RegExp match array (no for-in): own enumerable index, input, groups.
export function probe(): string {
  const m = /a(b)/.exec("xab");
  return m ? Object.keys(m).join(",") + "|" + Object.entries(m).length : "";
}
