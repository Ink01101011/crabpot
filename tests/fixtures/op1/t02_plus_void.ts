// J105-OP1: unary + (ToNumber through ToPrimitive, hint number), void, and how their answers print
// (String, JSON.stringify, template literals), against Node.
let calls: string[] = [];

class Meter {
  n: number;
  constructor(n: number) {
    this.n = n;
  }
  valueOf(): number {
    calls.push("valueOf");
    return this.n;
  }
  toString(): string {
    calls.push("toString");
    return "m" + this.n;
  }
}

class Label {
  toString(): string {
    calls.push("Label.toString");
    return "42";
  }
}

function show(v: unknown): string {
  if (typeof v === "number" && v === 0 && 1 / v < 0) {
    return "-0";
  }
  return typeof v + ":" + String(v);
}

function plus(v: unknown): unknown {
  return +v;
}

export function probe(): string {
  const inputs: unknown[] = ["", " 12 ", "1_000", "0b11", "-0", [], [5], {}, null, undefined, true, false, "0x1F", "1e3", " \n", "Infinity", "+5", "--5", 2.5, -0];
  const shown = inputs.map((v) => show(plus(v)));
  let big = "";
  try {
    plus(1n);
  } catch (e) {
    big = (e instanceof TypeError ? "TypeError:" : "other:") + (e as Error).message;
  }
  calls = [];
  const m = new Meter(3);
  const fromMeter = +m;
  const eqMeter = m == 3;
  const fromLabel = +new Label();
  const order = calls.slice();
  const v1 = void 0;
  const counted: number[] = [];
  const v2 = void counted.push(9);
  const prints = [String(+"-0"), JSON.stringify(+"-0"), `${+"-0"}`, String(+"3.0"), JSON.stringify([+"7", +"7.5", +[]]), `${+" 12 "}|${+true}`];
  return JSON.stringify([shown, big, fromMeter, eqMeter, fromLabel, order, v1 === undefined, typeof v2, counted, prints]);
}
