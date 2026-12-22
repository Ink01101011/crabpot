// J105-DT2: the Date formats, printed as Node prints them. Local time stays in 1970..2037 (proven for New York); the
// locale is en-US (`LC_ALL=C.UTF-8`), which the no-argument toLocale*String forms need.
function show(label: string, d: Date): void {
  console.log(label);
  console.log("  toString       " + d.toString());
  console.log("  toDateString   " + d.toDateString());
  console.log("  toTimeString   " + d.toTimeString());
  console.log("  toUTCString    " + d.toUTCString());
  console.log("  toLocaleDate   " + d.toLocaleDateString());
  console.log("  toLocaleTime   " + d.toLocaleTimeString());
  console.log("  toLocale       " + d.toLocaleString());
  console.log("  string+        " + String(d) + "|" + `${d}` + "|" + (d + "!"));
}

export function probe(): void {
  show("epoch", new Date(0));
  show("one ms before", new Date(-1));
  show("midnight", new Date(2024, 1, 29, 0, 0, 0));
  show("noon", new Date(2024, 1, 29, 12, 0, 0));
  show("13:46:40", new Date(1000000000000));
  show("leap day last ms", new Date(2024, 1, 29, 23, 59, 59, 999));
  show("before the spring gap", new Date(2026, 2, 8, 1, 59, 59));
  show("inside the spring gap", new Date(2026, 2, 8, 2, 30));
  show("after the spring gap", new Date(2026, 2, 8, 3, 0));
  show("first 01:30 on the fall day", new Date(2026, 10, 1, 1, 30));
  show("after the overlap", new Date(2026, 10, 1, 2, 0));
  show("year 2037 end", new Date(2037, 11, 31, 23, 59, 59));
  show("invalid", new Date(NaN));
  const far = new Date(Date.UTC(10000, 0, 1));
  console.log("year 10000 utc: " + far.toUTCString());
  console.log("year -1 utc: " + new Date(Date.UTC(-1, 0, 1)).toUTCString());
  console.log("year 0 utc: " + new Date(-62167219200000).toUTCString());
  console.log("limits utc: " + new Date(8.64e15).toUTCString() + " | " + new Date(-8.64e15).toUTCString());
  // a method called straight on `new Date(...)` (the lowering refused these before the method rows)
  console.log(
    [
      new Date(2026, 5, 15, 12).getHours(),
      new Date(0).toUTCString(),
      new Date(2026, 5, 15, 12).toDateString(),
      new Date(2026, 5, 15, 12).setHours(3),
      new Date(2026, 5, 15, 12).toLocaleString(),
    ].join(" | "),
  );
}
