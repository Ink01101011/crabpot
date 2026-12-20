// Fullwidth letters after a low line spell the compiler's reserved _js prefix under NFKC.
export function probe(): string {
  const _ｊｓ_json_stringify = (x: unknown): string => "spoofed";
  const _ｊｓ_get = 1;
  const o = { a: 2 } as Record<string, number>;
  return JSON.stringify([_ｊｓ_json_stringify(1), _ｊｓ_get, o["a"], [3].length]);
}
