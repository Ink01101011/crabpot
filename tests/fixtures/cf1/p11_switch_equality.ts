// J105-CF1: a switch compares with `===`: NaN matches nothing, 0 matches -0, objects by identity,
// '1' is not 1. The discriminant is evaluated once; case tests in order and only until one
// matches; `default` only after every case test ran.
let calls: string[] = [];

function t(name: string, v: unknown): unknown {
  calls.push(name);
  return v;
}

function pick(x: unknown, o: object): string {
  let out = "";
  switch (t("d", x)) {
    case t("a", NaN):
      out += "nan";
    case t("b", 0):
      out += "zero";
      break;
    default:
      out += "default";
    case t("c", o):
      out += "obj";
      break;
    case t("e", "1"):
      out += "str1";
  }
  return out;
}

export function probe(): string {
  const o = {};
  const r: string[] = [];
  for (const x of [NaN, -0, 0, o, {}, "1", 1]) {
    calls = [];
    r.push(pick(x, o) + ":" + calls.join(""));
  }
  return JSON.stringify(r);
}
