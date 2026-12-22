// J105-BYX (J105-BYR B2, B3, m1, m2): the binary classes read as values (their statics, an alias), `buf.fill` in
// every form lib/buffer.js `_fill` reads, and the TextDecoder label Node does not know. Each line is a string
// printed with console.log, so the bytes compare exactly with Node v26.13.0's (byx.node.stdout.txt).
function show(label: string, value: unknown): void {
  console.log(label + " " + JSON.stringify(value));
}

function failure(f: () => unknown): string {
  try {
    return "no error: " + JSON.stringify(f());
  } catch (e) {
    const x = e as Error & { code?: string };
    return x.name + " [" + x.code + "]: " + x.message + " | " + String(e);
  }
}

const hex = (b: Uint8Array): string => Buffer.from(b).toString("hex");

export function probe(): void {
  // B2: statics through the value.
  const B = Buffer;
  const U = Uint8Array;
  show("statics", [Buffer.poolSize, B.poolSize, U.BYTES_PER_ELEMENT, B.BYTES_PER_ELEMENT, B.name, U.name, B.length, U.length]);
  show("typeof statics", [typeof Buffer.from, typeof Buffer.isBuffer, typeof Buffer.alloc, typeof Buffer.allocUnsafe, typeof Buffer.allocUnsafeSlow, typeof Uint8Array.from, typeof Uint8Array.of, typeof U.fromBase64, typeof B.fromBase64]);
  show("same value", [Buffer.from === B.from, U.fromBase64 === Uint8Array.fromBase64, B.isBuffer === Buffer.isBuffer, U.from === Uint8Array.from]);
  show("alias calls", [B.from("a").toString(), B.isBuffer(B.alloc(1)), hex(B.alloc(2, 7)), B.allocUnsafe(3).length, B.allocUnsafeSlow(2).length, hex(U.from([1, 2, 300])), hex(U.of(4, 5)), hex(U.fromBase64("YQ==")), B.isBuffer(B.fromBase64("YQ=="))]);
  const from = Buffer.from;
  const isBuffer = B.isBuffer;
  const alloc = Buffer.alloc;
  show("unbound Buffer statics", [from("xy").toString(), isBuffer(from("z")), alloc(2, 1).length, from("a", "utf8", 0, 9).length]);
  const uFrom = U.from;
  const uOf = Uint8Array.of;
  show("unbound typed statics", [failure(() => uFrom([1])), failure(() => uOf(1))]);
  show("extra args ignored", [isBuffer(1, 2, 3), hex(B.alloc(2, 1, undefined, 4))]);
  // B3 and m2: buf.fill as lib/buffer.js _fill reads it.
  show("fill string", [hex(Buffer.alloc(4).fill("ab")), hex(Buffer.alloc(3).fill("6162", "hex")), Array.from(Buffer.alloc(4).fill("abc", 1)), Buffer.from("abcd").fill("x", 1, 3).toString()]);
  show("fill buffer", [Array.from(Buffer.alloc(4).fill(Buffer.from([1, 2]))), hex(Buffer.alloc(5).fill(new Uint8Array([9, 8]), 1)), hex(Buffer.alloc(4).fill(new Uint32Array([0x01020304])))]);
  show("fill number", [hex(Buffer.alloc(4).fill(257)), hex(Buffer.alloc(4).fill(-1, 2)), hex(Buffer.alloc(4).fill(1.9, 1, 3)), hex(Buffer.alloc(3).fill(true as unknown as number)), hex(Buffer.from("abc").fill(undefined as unknown as number))]);
  show("fill encodings", [hex(Buffer.alloc(4).fill("YWI=", "base64")), hex(Buffer.alloc(5).fill("é", 1, "latin1")), hex(Buffer.alloc(4).fill("\u{1F600}", "latin1")), hex(Buffer.alloc(4).fill("\u{1F600}")), hex(Buffer.alloc(6).fill("ab", "ucs2")), hex(Buffer.alloc(3).fill("A", "ascii"))]);
  show("fill empty and range", [hex(Buffer.from("abcd").fill("", 1)), hex(Buffer.from("abcd").fill(1, 3, 1)), hex(Buffer.from("abcd").fill(Buffer.from([]), 2, 2)), hex(Buffer.from("abcd").fill("x", 4))]);
  const same = Buffer.alloc(2);
  show("fill returns itself", [same.fill(1) === same]);
  show("fill errors", [
    failure(() => Buffer.alloc(4).fill(Buffer.from([]))),
    failure(() => Buffer.alloc(4).fill(new Uint8Array(0))),
    failure(() => Buffer.alloc(4).fill("zz", "hex")),
    failure(() => Buffer.alloc(4).fill("a", 1.5)),
    failure(() => Buffer.alloc(4).fill("a", -1)),
    failure(() => Buffer.alloc(4).fill(1, 0, 5)),
    failure(() => Buffer.alloc(4).fill(1, "1" as unknown as number)),
    failure(() => Buffer.alloc(4).fill(1, null as unknown as number)),
    failure(() => Buffer.alloc(4).fill("a", "bogus")),
    failure(() => Buffer.alloc(4).fill("a", 1, NaN)),
    failure(() => Buffer.alloc(4).fill("a", 2 ** 53)),
    failure(() => Buffer.alloc(4).fill(10n as unknown as number)),
  ]);
  show("alloc fill errors", [failure(() => Buffer.alloc(4, Buffer.from([]))), failure(() => Buffer.alloc(4, new Uint8Array(0))), hex(Buffer.alloc(4, "\u{1F600}", "latin1"))]);
  // m1: a label outside WHATWG's table.
  show("decoder labels", [
    failure(() => new TextDecoder("nope")),
    failure(() => new TextDecoder(" Nope ")),
    failure(() => new TextDecoder(5 as unknown as string)),
    failure(() => new TextDecoder(null as unknown as string)),
    new TextDecoder(" UTF8 ").encoding,
    new TextDecoder("UTF-16LE").encoding,
  ]);
}
