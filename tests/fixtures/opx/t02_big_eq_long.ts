// J105-OPX M2: a BigInt against a decimal string past Python's 4,300-digit conversion limit.
function eq(a: any, b: any): string {
  try { return String(a == b); } catch (e) { return (e as Error).name; }
}
function ne(a: any, b: any): string {
  try { return String(a != b); } catch (e) { return (e as Error).name; }
}
function big(digits: number): any {
  let v: any = 1n;
  const ten: any = 10n;
  for (let i = 1; i < digits; i++) { v = v * ten; }
  return v;
}
export function probe(): string {
  const out: string[] = [];
  const one: any = 1n;
  out.push("ones " + eq(one, "1".repeat(5000)) + " " + ne(one, "1".repeat(5000)));
  out.push("rev " + eq("1".repeat(5000), one));
  const p4400: any = big(4401);
  const t4400 = "1" + "0".repeat(4400);
  out.push("same " + eq(p4400, t4400) + " " + eq(t4400, p4400) + " " + ne(p4400, t4400));
  out.push("plus " + eq(p4400, "+" + t4400) + " " + eq(p4400, "00" + t4400));
  out.push("neg " + eq(p4400, "-" + t4400) + " " + eq(-p4400, "-" + t4400) + " " + eq(-p4400, t4400));
  out.push("off " + eq(p4400, "1" + "0".repeat(4399) + "1") + " " + eq(p4400, "1" + "0".repeat(4401)) + " " + eq(p4400, "1" + "0".repeat(4399)));
  out.push("pad " + eq(p4400, " \n" + t4400 + "\t "));
  out.push("zeros " + eq(0n, "0".repeat(5000)) + " " + eq(0n, "-" + "0".repeat(5000)) + " " + eq(one, "0".repeat(5000)));
  out.push("lead " + eq(one, "0".repeat(5000) + "1"));
  out.push("short " + eq(one, "1") + " " + eq(one, "01") + " " + eq(-one, "-1") + " " + eq(one, "-1") + " " + eq(0n, "-0"));
  const p4000: any = big(4001);
  out.push("edge " + eq(p4000, "1" + "0".repeat(4000)) + " " + eq(p4000, "1" + "0".repeat(3999)));
  const p4301: any = big(4301);
  out.push("edge2 " + eq(p4301, "1" + "0".repeat(4300)) + " " + eq(p4301, "1" + "0".repeat(4299)));
  return out.join("\n");
}
