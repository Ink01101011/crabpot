// J105-DT3: Date.parse and new Date(string) beyond ISO, as Node reads them in the shapes the subset lists.
function show(s: string): void {
  const t = Date.parse(s);
  const d = new Date(s);
  console.log(JSON.stringify(s) + " => " + String(t) + " " + String(d.getTime()) + " " + (Number.isNaN(t) ? "Invalid" : d.toISOString()));
}

export function probe(): void {
  show("x");
  show("");
  show("2026-12-21 10:00");
  show("2026-12-21 10:00:00.123");
  show("2026-12-21 10:00:00+05:30");
  show("2026/12/21");
  show("2026/1/5 10:30");
  show("12/21/2026");
  show("Mon, 21 Dec 2026 10:00:00 GMT");
  show("Tue, 21 Dec 2026 10:00:00 GMT");
  show("Mon, 21 Dec 2026 10:00:00 +0530");
  show("Mon Dec 21 2026 10:00:00 GMT-0500 (Eastern Standard Time)");
  show("Mon Dec 21 2026");
  show("Dec 21 2026");
  show("dec 21 2026");
  show("DEC 21 2026");
  show("December 21, 2026 10:00");
  show("21 Dec 2026");
  show("Feb 30 2026");
  show("Feb 29 2026");
  show("2026/02/30");
  show("Dec 32 2026");
  show("Dec 0 2026");
  show("2026/13/01");
  show("Dec 21 2026 25:00");
  show("Dec 21 2026 24:00");
  show("2026-03-08 02:30");
  show("2026-11-01 01:30");
  show("Dec 21 2026 10:00 GMT");
  show("Dec 21 2026 10:00 UTC");
  show("2026-12-21T10:00");
  show("2026-12-21");
  show("2026-12-21T10:00:00Z");
}
