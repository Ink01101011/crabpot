import { R, mk } from "./l05_lib.ts";

export function probe(): string {
  const m = mk().exec("a");
  return JSON.stringify([R.test("12-x"), R.lastIndex, R.exec("3-x 4-x")?.[1], String(R), R.flags, m === null ? null : m.index, mk() === mk(), mk().test("ba")]);
}
