// J105-CFX: for-in over a class that extends Error walks Error's own enumerable stackTraceLimit (V8): kept a loud refusal.
class E extends Error {
  code = 7;
}
export function probe(): string {
  const out: string[] = [];
  for (const k in E) out.push(k);
  return out.join(",");
}
