// J105-DTX (DTR M1): a receiver that is not a Date runs its own method of a Date method's name, and its answer
// passes through unchanged, whatever its type (DTR probes p28, p29, plus the answer used where a type would show).
// `getTime` / `toISOString` of such a receiver stay refused (`_js_date_method`, as at base): not covered here.
interface Clock {
  t: number;
  setTime(v: number): void;
  getHours(): number;
}
interface Rec {
  getDate(): string;
}
interface Odd {
  getFullYear(): string;
  setMonth(m: number): boolean;
  toDateString(): number;
  getDay(): undefined;
}

export function probe(): void {
  const c: Clock = { t: 0, setTime(v: number) { c.t = v; }, getHours: () => 3 };
  c.setTime(5);
  console.log(String(c.t), String(c.getHours()));
  const r: Rec = { getDate: () => "2026-12-21" };
  console.log(r.getDate());
  const o: Odd = { getFullYear: () => "12", setMonth: (m: number) => m > 3, toDateString: () => 41, getDay: () => undefined };
  const y = o.getFullYear();
  console.log(y + 1, typeof y, String(y === "12"));
  console.log(String(o.setMonth(5)), String(o.setMonth(1)), typeof o.setMonth(0));
  console.log(String(o.toDateString() + 1), typeof o.toDateString());
  console.log(String(o.getDay()), typeof o.getDay());
  const any1: any = { getMinutes: () => "m", setUTCHours: () => null };
  console.log(any1.getMinutes() + any1.getMinutes(), String(any1.setUTCHours(1)));
  const d = new Date(Date.UTC(2026, 11, 21, 10, 30));
  console.log(String(d.getUTCMinutes() + 1), typeof d.getUTCHours(), d.toUTCString());
  console.log(String(d.setUTCHours(1) + 1));
}
