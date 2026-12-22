// J105-DT1: observations that hold in TZ=UTC only (local time outside 1970..2037 is refused in New York).
function show(label: string, value: unknown): void {
  console.log(label + " => " + String(value));
}

function fields(d: Date): string {
  return [d.getFullYear(), d.getMonth(), d.getDate(), d.getHours(), d.getDay(), d.getTimezoneOffset(), d.getTime()].join(",");
}

export function probe(): void {
  show("year zero is 1900", fields(new Date(0, 0)));
  show("year 100", fields(new Date(100, 0)));
  show("year -1", fields(new Date(-1, 0)));
  show("year 1850", fields(new Date(1850, 0, 1)));
  show("year 2100", fields(new Date(2100, 6, 1)));
  show("String -5", String(new Date(Date.UTC(-5, 0, 1))));
  show("String 5", String(new Date(-62009366400000)));
  show("String 12345", String(new Date(Date.UTC(12345, 0, 1))));
  show("String -12345", String(new Date(Date.UTC(-12345, 0, 1))));
  show("edge", new Date(8.64e15).toISOString());
  show("negative edge", String(new Date(-8.64e15)));
  show("past edge", new Date(8.64e15 + 1).getTime());
  show("Date.UTC year 0", new Date(Date.UTC(0, 0, 1)).toISOString());
  show("before 1970", String(new Date(-1)));
  show("Date.parse local", Date.parse("1950-07-01T12:00"));
}
