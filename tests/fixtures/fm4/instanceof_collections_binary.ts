export function probe(): string {
  const vs: unknown[] = [new Map(), new Set(), new Uint8Array(2), new ArrayBuffer(2), new DataView(new ArrayBuffer(1)), [], {}];
  return vs.map((v) => [v instanceof Map, v instanceof Set, v instanceof Uint8Array, v instanceof ArrayBuffer,
    v instanceof DataView, v instanceof Object].map((b) => (b ? 1 : 0)).join('')).join(',');
}
