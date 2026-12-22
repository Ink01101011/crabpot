// J105-DT2: Dates in arithmetic, where the other operand is `any` (the lowering cannot type a Date): subtraction,
// products, comparisons and the unary plus are ToNumber of each Date, as in Node.
function show(label: string, value: unknown): void {
  console.log(label + " => " + String(value));
}

export function probe(): void {
  const a: any = new Date(1000000000000);
  const b: any = new Date(999999999000);
  show("a - b", a - b);
  show("b - a", b - a);
  show("a - 1", a - 1);
  show("a * 2", a * 2);
  show("a / 1000", a / 1000);
  show("a % 7", a % 7);
  show("-a", -a);
  show("+a", +a);
  show("a > b", a > b);
  show("a < b", a < b);
  show("a >= a", a >= a);
  show("invalid - a", new Date(NaN) - a);
  const days: number = (a - b) / 86400000;
  show("days", days);
  const d1 = new Date(2026, 2, 8, 12);
  const d2 = new Date(2026, 2, 7, 12);
  show("across the spring change", (d1 as any) - (d2 as any));
  show("a == a", a == a);
  show("a - '5'", a - "5");
}
