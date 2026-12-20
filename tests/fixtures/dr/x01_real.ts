// DR13: the four real patterns against valid, invalid, astral and lone-surrogate values.
const H40 = "0123456789abcdef0123456789abcdef01234567";
const H64 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

const X: string[] = [
  "^([0-9a-f]{40}|[0-9a-f]{64})$",
  "^[A-Za-z0-9][A-Za-z0-9._-]*$",
  "^sha256:[0-9a-f]{64}$",
  "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{3}Z$",
];

const SUBJECTS: string[][] = [
  [H40, H64, H40 + "0", H64.toUpperCase(), "a😀", "😀", "\ud800", "a\udc00", "", H40 + "\n"],
  ["abc.def-1_2", "A", "-abc", "a b", "a😀", "😀", "\ud800", "a\udc00", "", "abc\n"],
  ["sha256:" + H64, "sha256:" + H64.toUpperCase(), "sha256:12", "sha256:" + H64 + "\n", "sha256:😀", "😀", "sha256:\ud800", "a\udc00", "", "SHA256:" + H64],
  ["2026-12-19T10:20:30.123Z", "2026-12-19 10:20:30.123Z", "2026-12-19T10:20:30.123Z\n", "2026-12-19T10:20:30.123z", "2026-12-19T10:20:30.123😀", "😀", "2026-12-19T10:20:30.12\ud800", "a\udc00", "", "2026-12-19T١٠:20:30.123Z"],
];

function one(p: string, s: string): unknown {
  const re = new RegExp(p, "u");
  const m = re.exec(s);
  const first = m?.[0];
  const matched = s.match(new RegExp(p, "u"));
  return [re.test(s), first === undefined ? null : first, matched === null ? null : matched.length];
}

export function probe(): string {
  const out: unknown[] = [];
  for (let i = 0; i < X.length; i++) {
    for (const s of SUBJECTS[i]) {
      out.push(one(X[i], s));
    }
  }
  return JSON.stringify(out);
}
