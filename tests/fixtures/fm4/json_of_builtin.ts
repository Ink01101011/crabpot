export function probe(): string {
  return [JSON.stringify({ f: String, a: 1 }), JSON.stringify([Map]), String(JSON.stringify(Number))].join('|');
}
