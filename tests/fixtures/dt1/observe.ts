// J105-DT1: observations of the Date value that could differ silently, printed as strings so the bytes compare with
// Node's. Every line holds in both zones the gate runs (TZ=UTC and TZ=America/New_York): local time here stays in
// 1970..2037, the range proven for New York.
function show(label: string, value: unknown): void {
  console.log(label + " => " + String(value));
}

function fields(d: Date): string {
  return [
    d.getFullYear(),
    d.getMonth(),
    d.getDate(),
    d.getHours(),
    d.getMinutes(),
    d.getSeconds(),
    d.getMilliseconds(),
    d.getDay(),
    d.getTimezoneOffset(),
    d.getTime(),
  ].join(",");
}

function offset(d: Date): number {
  return d.getTimezoneOffset();
}

function utcFields(d: Date): string {
  return [
    d.getUTCFullYear(),
    d.getUTCMonth(),
    d.getUTCDate(),
    d.getUTCHours(),
    d.getUTCMinutes(),
    d.getUTCSeconds(),
    d.getUTCMilliseconds(),
    d.getUTCDay(),
  ].join(",");
}

export function probe(): void {
  show("gap 2026-03-08 02:30", fields(new Date(2026, 2, 8, 2, 30)));
  show("overlap 2026-11-01 01:30", fields(new Date(2026, 10, 1, 1, 30)));
  show("gap iso local", new Date("2026-03-08T02:30").getTime());
  show("overlap iso local", new Date("2026-11-01T01:30").getTime());
  show("before the gap", fields(new Date(2026, 2, 8, 1, 59, 59, 999)));
  show("after the gap", fields(new Date(2026, 2, 8, 3, 0)));
  show("offset a minute before spring", offset(new Date(Date.UTC(2026, 2, 8, 6, 59))));
  show("offset at spring", offset(new Date(Date.UTC(2026, 2, 8, 7, 0))));
  show("offset a minute before fall", offset(new Date(Date.UTC(2026, 10, 1, 5, 59))));
  show("offset at fall", offset(new Date(Date.UTC(2026, 10, 1, 6, 0))));
  show("offset january", offset(new Date(2026, 0, 15)));
  show("offset july", offset(new Date(2026, 6, 15)));
  show("last ms of a day", fields(new Date(2026, 11, 21, 23, 59, 59, 999)));
  show("day zero", fields(new Date(2026, 0, 0)));
  show("month twelve", fields(new Date(2026, 12)));
  show("month negative", fields(new Date(2026, -1, 1)));
  show("two-digit year", fields(new Date(99, 0)));
  show("2037 end", fields(new Date(2037, 11, 31, 23, 59, 59, 999)));
  show("1970 start", fields(new Date(1970, 0, 1)));
  show("nan", new Date(NaN).getTime());
  show("nan fields", fields(new Date(NaN)));
  show("nan field", new Date(2026, NaN).getTime());
  show("date-only iso", new Date("2026-12-21").getTime());
  show("local iso", new Date("2026-12-21T00:00").getTime());
  show("local iso ms", new Date("2026-07-01T12:00:00.5").getTime());
  show("Date.parse local", Date.parse("2026-07-01T12:00"));
  show("Date.parse T24", Date.parse("2026-07-01T24:00"));
  show("ms truncation up", new Date(1.9).getTime());
  show("ms truncation down", new Date(-1.9).getTime());
  show("ms field fraction", new Date(2026, 0, 1, 0, 0, 0, 1.9).getTime());
  show("String epoch", String(new Date(0)));
  show("String july", String(new Date(2026, 6, 15)));
  show("template", `${new Date(86400000)}`);
  show("toString", new Date(2026, 2, 8, 3, 0).toString());
  show("String invalid", String(new Date(NaN)));
  show("plus", new Date(0) + 1);
  show("JSON", JSON.stringify({ d: new Date(0) }));
  show("JSON invalid", JSON.stringify({ d: new Date(NaN) }));
  show("JSON array", JSON.stringify([new Date(86400000)]));
  const five = new Date(5);
  show("toJSON", five.toJSON());
  const invalid = new Date(NaN);
  show("toJSON invalid", invalid.toJSON());
  show("toISOString", new Date(2026, 0, 1).toISOString());
  try {
    show("toISOString invalid", new Date(NaN).toISOString());
  } catch (e) {
    show("toISOString invalid throws", (e as Error).name + ": " + (e as Error).message);
  }
  const a = new Date(1);
  const b = new Date(1);
  show("identity", [a === b, a === a, a !== b].join(","));
  show("loose to its string", a == (a.toString() as unknown));
  show("instanceof", [a instanceof Date, ({} as unknown) instanceof Date].join(","));
  show("typeof", typeof a);
  show("truthy invalid", !!new Date(NaN));
  show("unary plus", +new Date(7));
  show("Number", Number(new Date(3)));
  show("isNaN", [isNaN(new Date(NaN) as unknown as number), isNaN(new Date(3) as unknown as number)].join(","));
  show("less", (new Date(5) as unknown as number) < (new Date(2) as unknown as number));
  show("greater", (new Date(5) as unknown as number) > (new Date(2) as unknown as number));
  show("valueOf", new Date(12.5).valueOf());
  show("getTime", new Date(12.5).getTime());
  show("copy", [new Date(new Date(9)).getTime(), new Date(a) === a].join(","));
  show("Date.UTC year", Date.UTC(2026));
  show("Date.UTC none", Date.UTC());
  show("Date.UTC two-digit", Date.UTC(99, 0));
  show("utc fields", utcFields(new Date(2026, 10, 1, 1, 30)));
  show("keys", Object.keys(new Date(0)).length);
  show("ISO fused string", new Date("2026-12-21T00:00").toISOString());
  show("getUTC fused string", new Date("2026-12-21T00:00").getUTCHours());
}
