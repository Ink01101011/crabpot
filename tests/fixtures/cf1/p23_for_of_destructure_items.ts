// J105-CF1 (J105-VR3's finding): destructuring each item of a for-of: an item that does not
// iterate throws V8's TypeError; a string item iterates by code point, a Map item by its entries,
// a Set item by its values; a short array reads `undefined`.
function pairs(items: unknown[]): string {
  const out: string[] = [];
  try {
    for (const [a, b] of items as Array<[unknown, unknown]>) {
      out.push(String(a) + "," + String(b));
    }
  } catch (e) {
    out.push((e as Error).constructor.name + ": " + (e as Error).message);
  }
  return out.join(" ");
}

function firsts(rows: number[][]): string {
  const out: string[] = [];
  try {
    for (const [a] of rows) {
      out.push(String(a));
    }
  } catch (e) {
    out.push((e as Error).message);
  }
  return out.join(" ");
}

export function probe(): string {
  return JSON.stringify([
    pairs([[1, 2], [3]]),
    pairs([1]),
    pairs([{}]),
    pairs([null]),
    pairs([undefined]),
    pairs([true]),
    pairs([10n]),
    pairs(["ab", "\u{1F600}z", "q"]),
    pairs([new Map([["k", 1], ["l", 2]])]),
    pairs([new Set([7, 8])]),
    pairs([[5, 6], 7]),
    firsts([[1], [2, 3]]),
    firsts([[1], 2 as unknown as number[]]),
  ]);
}
