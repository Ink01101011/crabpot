class Money {
  readonly cents: number; readonly currency: string;
  static formats: Record<string, (s: string) => string> = { USD: (s) => `$${s}`, THB: (s) => `${s} ฿`, EUR: (s) => `€${s}` };
  constructor(cents: number, currency = 'USD') {
    if (!Number.isInteger(cents)) throw new TypeError('cents must be an integer: ' + cents);
    this.cents = cents; this.currency = currency;
  }
  add(other: Money): Money {
    if (other.currency !== this.currency) throw new Error(`mismatch ${this.currency}/${other.currency}`);
    return new Money(this.cents + other.cents, this.currency);
  }
  toString() {
    const sign = this.cents < 0 ? '-' : '';
    const [whole, frac] = (Math.abs(this.cents) / 100).toFixed(2).split('.');
    const grouped = whole.replace(/\B(?=(\d{3})+(?!\d))/g, ',');
    return sign + Money.formats[this.currency](`${grouped}.${frac}`);
  }
}
class Table {
  rows: string[][] = [];
  widths: number[] = [];
  head: string[];
  constructor(...head: string[]) { this.head = head; this.add(...head); }
  add(...cells: unknown[]) {
    const row = cells.map((c) => String(c));
    row.forEach((c, i) => { this.widths[i] = Math.max(this.widths[i] ?? 0, [...c].length); });
    this.rows.push(row);
    return this;
  }
  render(): string {
    const line = this.widths.map((w) => '-'.repeat(w)).join('+');
    const [h, ...body] = this.rows.map((r) => r.map((c, i) => (/^[-$€]|\d$/.test(c) ? c.padStart(this.widths[i]) : c.padEnd(this.widths[i]))).join('|'));
    return [h, line, ...body].join('\n');
  }
}
const pad = (n: number, w = 2) => String(n).padStart(w, '0');
function stamp(d: Date, pattern: string) {
  const parts: Record<string, string> = { yyyy: pad(d.getUTCFullYear(), 4), MM: pad(d.getUTCMonth() + 1), dd: pad(d.getUTCDate()), HH: pad(d.getUTCHours()), mm: pad(d.getUTCMinutes()), E: 'Sun Mon Tue Wed Thu Fri Sat'.split(' ')[d.getUTCDay()] };
  return pattern.replace(/yyyy|MM|dd|HH|mm|E/g, (k) => parts[k]);
}
export function probe() {
  const t = new Table('item', 'qty', 'total');
  const items = [{ name: 'tea', qty: 3, price: 12345 }, { name: 'ชาเย็น', qty: 1000, price: 4550 }, { name: 'refund 😀', qty: -1, price: 99 }];
  let sum = new Money(0);
  for (const { name, qty, price } of items) {
    const line = new Money(price * qty);
    sum = sum.add(line);
    t.add(name, qty, line);
  }
  t.add('sum', '', sum);
  const out: unknown[] = [t.render(), `${sum}`, sum + '!', sum.cents];
  for (const bad of [() => new Money(1.5), () => sum.add(new Money(1, 'THB')), () => String(new Money(5, 'JPY'))]) {
    try { out.push(bad()); } catch (e) { out.push([(e as Error).constructor.name, (e as Error).message]); }
  }
  const d = new Date('2026-02-28T23:59:00Z');
  const later = new Date(d.getTime() + 60_000);
  d.setUTCDate(d.getUTCDate() + 1);
  out.push(stamp(d, 'E yyyy-MM-dd HH:mm'), stamp(later, 'dd/MM/yyyy E'), later < d, +d - +later, JSON.stringify({ d, later }));
  out.push((1234567.891).toLocaleString('en-US'), (0.1 + 0.2).toPrecision(3), (255).toString(16).toUpperCase());
  return JSON.stringify(out);
}
