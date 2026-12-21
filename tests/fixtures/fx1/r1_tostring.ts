class K {
  toString(radix?: number): string {
    return "K" + radix;
  }
}
class L {
  name = "l";
}
class M {
  toString(): string {
    return "M";
  }
}
function go(x: K | number): string {
  return x.toString(16);
}
function none(x: K | number): string {
  return x.toString();
}
function two(x: K | number): string {
  return x.toString(2, 9);
}
function other(x: L | M | number): string {
  return x.toString(8);
}
export function probe(): string {
  const k = new K();
  return [
    go(k), go(255), none(k), none(255), two(k), two(5),
    new K().toString(1, 2), String(k), `${k}`, other(new L()), other(new M()), other(8),
    new M().toString(16),
  ].join("|");
}
class E extends Error {}
function err(x: E | number): string {
  return x.toString(16);
}
export function probeError(): string {
  return [err(new E("m")), err(31)].join("|");
}
