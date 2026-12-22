// J105-DTX (DTR m1): a compiled class that declares `getTime`, `toISOString`, `toJSON` or a Date setter's name sends
// `x.<name>()` through the class dispatch; a Date receiver still runs its own method (DTR probes p30, p42).
class Alarm {
  h = 0;
  setHours(h: number): number {
    this.h = h;
    return h * 10;
  }
  getTime(): number {
    return 99;
  }
}
class Stamp {
  toISOString(): string {
    return "stamp";
  }
  toJSON(): string {
    return "j";
  }
  valueOf(): number {
    return 3;
  }
}
function both(x: any): string {
  return String(x.setHours(4, 5));
}

export function probe(): void {
  const a = new Alarm();
  const d = new Date(Date.UTC(2026, 0, 1));
  console.log(String(a.setHours(3)), String(a.getTime()));
  console.log(String(d.setHours(1, 2, 3)), String(d.getTime()));
  console.log(both(a), both(new Date(Date.UTC(2026, 5, 1))));
  const st = new Stamp();
  const e = new Date(0);
  console.log(st.toISOString(), e.toISOString());
  console.log(String(st.valueOf()), String(e.valueOf()));
  console.log(st.toJSON(), e.toJSON());
  console.log(String(new Date(NaN).toJSON()));
}
