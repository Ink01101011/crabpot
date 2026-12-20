function viaU(p: string, v: string): boolean {
  return new RegExp(p, "u").test(v);
}

function globalThrice(p: string, s: string): boolean[] {
  const r = new RegExp(p, "g");
  return [r.test(s), r.test(s), r.test(s)];
}

function plain(p: string, v: string): boolean {
  return new RegExp(p).test(v);
}

function execParts(p: string, v: string): (string | number | null)[] {
  const m = new RegExp(p).exec(v);
  return m === null ? [null, null] : [m[0], m.index];
}

function noArgs(v: string): boolean {
  return new RegExp(undefined).test(v);
}

function noFlags(p: string, v: string, f?: string): boolean {
  return new RegExp(p, f).test(v);
}

function build(p: string, f: string): string {
  try {
    new RegExp(p, f);
    return "ok";
  } catch (e) {
    return (e instanceof SyntaxError ? "S:" : "?:") + (e as Error).name;
  }
}

export function probe(): string {
  const out: unknown[] = [];
  const x1 = "^([0-9a-f]{40}|[0-9a-f]{64})$";
  const x2 = "^[A-Za-z0-9][A-Za-z0-9._-]*$";
  const x3 = "^sha256:[0-9a-f]{64}$";
  const x4 = "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{3}Z$";
  const hex40 = "0123456789abcdef0123456789abcdef01234567";
  const hex64 = hex40 + "89abcdef01234567".repeat(1) + "89abcdef";
  out.push(viaU(x1, hex40), viaU(x1, hex64), viaU(x1, hex40 + "0"), viaU(x1, "XYZ"));
  out.push(viaU(x2, "abc.def-1_2"), viaU(x2, "-abc"), viaU(x2, ""));
  out.push(viaU(x3, "sha256:" + hex64), viaU(x3, "sha256:12"));
  out.push(viaU(x4, "2026-12-19T10:20:30.123Z"), viaU(x4, "2026-12-19 10:20:30.123Z"));
  out.push(globalThrice("a", "aa"));
  out.push(plain("a", "A"));
  out.push(execParts("b+", "abbc"), execParts("z", "abbc"));
  out.push(noArgs(""), noArgs("x"));
  out.push(noFlags("b", "abc", undefined));
  out.push(build("(", "u"), build("a", "gg"), build("a", "g"));
  return JSON.stringify(out);
}
