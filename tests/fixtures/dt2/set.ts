// J105-DT2: the Date setters, observed where they could differ silently, printed as strings so the bytes compare with
// Node's. Local time stays in 1970..2037 (the range proven for New York) and every line holds in both gate zones.
function show(label: string, d: Date, r: unknown): void {
  console.log(label + " => " + String(r) + " " + String(d.getTime()));
}

export function probe(): void {
  let d = new Date(2026, 0, 31, 12, 0, 0, 0);
  show("setMonth(1) on Jan 31", d, d.setMonth(1));
  d = new Date(2026, 0, 31, 12);
  show("setDate(0)", d, d.setDate(0));
  d = new Date(2024, 1, 29, 12);
  show("setFullYear(2025) on Feb 29", d, d.setFullYear(2025));
  d = new Date(2024, 1, 29, 12);
  show("setFullYear(2028) on Feb 29", d, d.setFullYear(2028));
  d = new Date(2026, 2, 8, 0, 30);
  show("setHours(2, 30) on the spring change", d, d.setHours(2, 30));
  d = new Date(2026, 10, 1, 0, 30);
  show("setHours(1, 30) on the fall change", d, d.setHours(1, 30));
  d = new Date(2026, 2, 7, 12);
  show("setDate(8) across the spring change", d, d.setDate(8));
  d = new Date(2026, 2, 7, 12);
  show("setHours(36) across the spring change", d, d.setHours(36));
  d = new Date(2026, 5, 15, 12);
  show("setMonth(11, 31)", d, d.setMonth(11, 31));
  d = new Date(2026, 5, 15, 12);
  show("setHours(1, 2, 3, 4)", d, d.setHours(1, 2, 3, 4));
  d = new Date(2026, 5, 15, 12);
  show("setMinutes(90)", d, d.setMinutes(90));
  d = new Date(2026, 5, 15, 12);
  show("setSeconds(-1)", d, d.setSeconds(-1));
  d = new Date(2026, 5, 15, 12);
  show("setMilliseconds(1500)", d, d.setMilliseconds(1500));
  d = new Date(NaN);
  show("setHours(1) on an invalid Date", d, d.setHours(1));
  d = new Date(NaN);
  show("setMonth(1) on an invalid Date", d, d.setMonth(1));
  d = new Date(NaN);
  show("setFullYear(2026) on an invalid Date", d, d.setFullYear(2026));
  d = new Date(NaN);
  show("setFullYear(2026, 5, 15) on an invalid Date", d, d.setFullYear(2026, 5, 15));
  d = new Date(NaN);
  show("setTime(5) on an invalid Date", d, d.setTime(5));
  d = new Date(2026, 5, 15);
  show("setHours(NaN)", d, d.setHours(NaN));
  d = new Date(2026, 5, 15);
  show("setDate()", d, d.setDate());
  d = new Date(2026, 5, 15);
  show("setMonth(2.9)", d, d.setMonth(2.9));
  d = new Date(2026, 5, 15);
  show("setMonth(-1.9)", d, d.setMonth(-1.9));
  d = new Date(2026, 5, 15);
  show("setFullYear(1e7)", d, d.setFullYear(1e7));
  d = new Date(2026, 5, 15);
  show("setUTCHours(25)", d, d.setUTCHours(25));
  d = new Date(2026, 5, 15);
  show("setUTCDate(0)", d, d.setUTCDate(0));
  d = new Date(2026, 5, 15);
  show("setUTCMonth(12, 1)", d, d.setUTCMonth(12, 1));
  d = new Date(2026, 5, 15);
  show("setUTCFullYear(2024, 1, 29)", d, d.setUTCFullYear(2024, 1, 29));
  d = new Date(2026, 5, 15);
  show("setUTCMinutes(1, 2, 3)", d, d.setUTCMinutes(1, 2, 3));
  d = new Date(2026, 5, 15);
  show("setUTCSeconds(1, 2)", d, d.setUTCSeconds(1, 2));
  d = new Date(2026, 5, 15);
  show("setUTCMilliseconds(-1)", d, d.setUTCMilliseconds(-1));
  d = new Date(0);
  show("setTime(1.9)", d, d.setTime(1.9));
  d = new Date(0);
  show("setTime(-0)", d, d.setTime(-0));
  d = new Date(0);
  show("setTime(8.64e15 + 1)", d, d.setTime(8.64e15 + 1));
  d = new Date(0);
  show("setTime('12')", d, d.setTime("12" as any));
  d = new Date(0);
  const e = new Date(12);
  show("setTime(Date)", d, d.setTime(e as any));
}
