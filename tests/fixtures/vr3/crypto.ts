// J105-VR3: crypto.getRandomValues as uuid's rng uses it, shown by properties (the bytes are random): the same view
// comes back, its length kept, every value in range; the limit and the DataView errors. Compared with Node v26.13.0's
// output (crypto.node.stdout.txt).
function show(label: string, value: unknown): void {
  console.log(label + " " + JSON.stringify(value));
}

const rnds8 = new Uint8Array(16);

function rng(): Uint8Array {
  return crypto.getRandomValues(rnds8);
}

export function probe(): void {
  const a = rng();
  show("same pool", [a === rnds8, rng() === a, a.length]);
  const hex = Array.from(a, (x) => (x + 0x100).toString(16).slice(1)).join("");
  show("hex", [hex.length, /^[0-9a-f]{32}$/.test(hex)]);
  const words = globalThis.crypto.getRandomValues(new Uint32Array(64));
  show("words", [words.length, Array.from(words).every((x) => x >= 0 && x <= 0xffffffff && Number.isInteger(x)), Array.from(words).some((x) => x > 0xffff)]);
  const big = new Uint8Array(70000);
  const part = crypto.getRandomValues(big.subarray(100, 65636));
  show("subarray", [part.length, big[0], big[69999], Array.from(part).some((x) => x !== 0)]);
  try {
    crypto.getRandomValues(big);
  } catch (e) {
    const x = e as Error & { code: number };
    show("quota", [x.name, x.message, x.code, x instanceof Error]);
  }
  try {
    crypto.getRandomValues(new DataView(big.buffer) as unknown as Uint8Array);
  } catch (e) {
    const x = e as Error & { code: number };
    show("mismatch", [x.name, x.message, x.code]);
  }
  show("object", [typeof crypto, String(crypto), Object.keys(crypto)]);
}
