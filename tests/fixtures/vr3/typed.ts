// J105-VR3: Uint8Array and Uint32Array, every observation a typed array could answer silently wrong. Each line is a
// string, printed with console.log, so the bytes compare exactly with Node v26.13.0's (typed.node.stdout.txt).
function show(label: string, value: unknown): void {
  console.log(label + " " + JSON.stringify(value));
}

export function probe(): void {
  const u8 = new Uint8Array(6);
  u8[0] = 256;
  u8[1] = -1;
  u8[2] = 1.7;
  u8[3] = NaN;
  u8[4] = "300" as unknown as number;
  u8[5] = -0;
  show("u8 wraps", Array.from(u8));
  const u32 = new Uint32Array(3);
  u32[0] = -1;
  u32[1] = 2 ** 32 + 5;
  u32[2] = 1e21;
  show("u32 wraps", Array.from(u32));
  show("of/from", [Array.from(Uint8Array.of(1, 255, 256)), Array.from(Uint32Array.from([1, -1], (x: number) => x * 2))]);
  show("out of range", [u8[6], u8[-1], u8.length, u8.byteLength, u32.byteLength, u32.BYTES_PER_ELEMENT]);
  u8[9] = 1;
  show("write past the end dropped", Object.keys(u8));
  const base = Uint8Array.of(1, 2, 3, 4);
  const sub = base.subarray(1, 3);
  const view = new Uint8Array(base.buffer, 2);
  const copy = base.slice(1, 3);
  sub[0] = 20;
  view[1] = 40;
  copy[0] = 99;
  show("views share, slice copies", [Array.from(base), Array.from(sub), Array.from(view), Array.from(copy)]);
  show("offsets", [sub.byteOffset, view.byteOffset, copy.byteOffset, sub.buffer === base.buffer, copy.buffer === base.buffer]);
  const words = new Uint32Array(2);
  words[0] = 0x01020304;
  show("host byte order", Array.from(new Uint8Array(words.buffer)));
  show("json", JSON.stringify(Uint8Array.of(1, 2)));
  show("keys", Object.keys(Uint8Array.of(1, 2)));
  show("isArray, typeof, String", [Array.isArray(base), typeof base, String(Uint8Array.of(1, 2)), `${Uint32Array.of(7)}`]);
  const seen: number[] = [];
  for (const x of base) seen.push(x);
  const [d0, d1] = Uint8Array.of(7, 8);
  show("for-of, spread, destructure", [seen, [...Uint8Array.of(5, 6)], [d0, d1]]);
  const target = new Uint8Array(4);
  target.set([1, 2], 1);
  target.set(Uint32Array.of(258), 3);
  show("set", Array.from(target));
  show("fill", [Array.from(new Uint8Array(3).fill(300)), Array.from(Uint8Array.of(1, 2, 3).fill(9, -1))]);
  let err = "none";
  try {
    new Uint8Array(-1);
  } catch (e) {
    err = (e as Error).name + ": " + (e as Error).message;
  }
  show("negative length", err);
  let err2 = "none";
  try {
    new Uint32Array(new Uint8Array(6).buffer);
  } catch (e) {
    err2 = (e as Error).name + ": " + (e as Error).message;
  }
  show("byte length not a multiple", err2);
}
