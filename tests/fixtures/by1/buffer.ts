// J105-BY1 (C12a): Buffer.from / alloc / allocUnsafe / toString / equals / views, every observation a Buffer could
// answer silently wrong. Each line is a string printed with console.log, so the bytes compare exactly with Node
// v26.13.0's (buffer.node.stdout.txt). Where Node leaves a value unspecified (the contents of allocUnsafe, where in
// the pool a small Buffer sits) only its shape is printed.
function show(label: string, value: unknown): void {
  console.log(label + " " + JSON.stringify(value));
}

function failure(f: () => unknown): string {
  try {
    return "no error: " + String(f());
  } catch (e) {
    const x = e as Error & { code?: string };
    return x.name + " [" + x.code + "]: " + x.message;
  }
}

const hex = (b: Buffer): string => b.toString("hex");

export function probe(): void {
  show("utf8 round trip", [Buffer.from("héllo €😄").toString(), hex(Buffer.from("héllo €😄")), Buffer.from("é").length]);
  show("lone surrogates", [hex(Buffer.from("\ud800")), hex(Buffer.from("a\udc00b")), hex(Buffer.from("\ud83d" + "\ude04"))]);
  show("ucs2", [hex(Buffer.from("a😄", "ucs2")), Buffer.from("a😄", "utf16le").toString("utf16le"), hex(Buffer.from("\ud800a", "utf-16le"))]);
  show("latin1 ascii binary", [hex(Buffer.from("é€😄", "latin1")), hex(Buffer.from("é€", "ascii")), Buffer.from([0xe9, 0x41, 0x80]).toString("latin1"), Buffer.from([0xe9, 0x41, 0x80]).toString("ascii")]);
  show("hex", [hex(Buffer.from("abc", "hex")), hex(Buffer.from("abzz12", "hex")), hex(Buffer.from("12zz34", "hex")), Buffer.from("0xab", "hex").length, hex(Buffer.from("ABcd", "hex"))]);
  show("base64", [Buffer.from("YWJj", "base64").toString(), hex(Buffer.from("YQ", "base64")), hex(Buffer.from(" Y W\nJj ", "base64")), hex(Buffer.from("YQ==YQ==", "base64"))]);
  show("base64 odd", [hex(Buffer.from("Y!Q=", "base64")), hex(Buffer.from("YW!Jj", "base64")), hex(Buffer.from("YWé", "base64")), Buffer.from("Y", "base64").length, Buffer.from("====", "base64").length]);
  show("base64 alphabets", [hex(Buffer.from("_-8", "base64")), hex(Buffer.from("/+8", "base64url")), Buffer.from([251, 255, 254, 1]).toString("base64"), Buffer.from([251, 255, 254, 1]).toString("base64url")]);
  show("encode names", ["UTF8", "Utf-8", "HEX", "Base64", "LATIN1", "UCS2"].map((e) => hex(Buffer.from("ab", e as BufferEncoding))));
  show("default encoding", [Buffer.from("ab", 5 as unknown as BufferEncoding).length, Buffer.from("ab", null as unknown as BufferEncoding).length, Buffer.from("ab", "").length]);
  show("unknown encoding", [failure(() => Buffer.from("a", "xyz" as BufferEncoding)), failure(() => Buffer.from("", "xyz" as BufferEncoding)), failure(() => Buffer.from("a").toString("xyz" as BufferEncoding)), failure(() => Buffer.from("a").toString(5 as unknown as BufferEncoding))]);
  show("decode utf8", [JSON.stringify(Buffer.from([0xff, 0x41, 0xc3, 0x28, 0xe2, 0x82]).toString()), JSON.stringify(Buffer.from([0xef, 0xbb, 0xbf, 0x41]).toString())]);
  show("decode ucs2", [JSON.stringify(Buffer.from([0x3d, 0xd8, 0x04, 0xde, 0x41]).toString("ucs2")), JSON.stringify(Buffer.from([0x3d, 0xd8, 0x41, 0x00]).toString("utf16le"))]);
  show("toString range", [Buffer.from("abcdef").toString("utf8", 1, 3), Buffer.from("abcdef").toString("utf8", 3, 1), Buffer.from("abcdef").toString("utf8", -2), Buffer.from("abcdef").toString("utf8", 1, 99), Buffer.from("abcdef").toString("utf8", NaN, 3), Buffer.from("abcdef").toString("utf8", "2" as unknown as number), Buffer.from("abcdef").toString("utf8", 9)]);
  show("from array", [hex(Buffer.from([1, 2, 300, -1, 1.7, "5", NaN, "x", null, undefined, true] as unknown as number[])), hex(Buffer.from([[1], {}] as unknown as number[])), Buffer.from([]).length]);
  show("from array like", [hex(Buffer.from({ length: 2, "0": 5, "1": 6 } as unknown as number[])), hex(Buffer.from({ type: "Buffer", data: [7, 8] } as unknown as number[]))]);
  const u = new Uint8Array([1, 2, 3]);
  const copy = Buffer.from(u);
  u[0] = 9;
  show("typed array is copied", [hex(copy), u[0], copy.buffer === u.buffer, hex(Buffer.from(new Uint32Array([1, 258])))]);
  const ab = new ArrayBuffer(8);
  const shared = Buffer.from(ab);
  new Uint8Array(ab)[0] = 9;
  shared[1] = 7;
  show("arraybuffer is shared", [hex(shared), shared.buffer === ab, shared.byteOffset, shared.length, Array.from(new Uint8Array(ab))]);
  show("arraybuffer window", [Buffer.from(ab, 2, 3).byteOffset, Buffer.from(ab, 2, 3).length, Buffer.from(ab, 2).length, Buffer.from(ab, "1" as unknown as number).byteOffset, Buffer.from(ab, NaN).byteOffset, Buffer.from(ab, 2, -5).length, Buffer.from(ab, 8).length]);
  show("arraybuffer errors", [failure(() => Buffer.from(ab, 9)), failure(() => Buffer.from(ab, 1, 9)), failure(() => Buffer.from(ab, -1))]);
  show("from errors", [failure(() => Buffer.from(1 as unknown as string)), failure(() => Buffer.from(undefined as unknown as string)), failure(() => Buffer.from(null as unknown as string)), failure(() => Buffer.from(true as unknown as string)), failure(() => Buffer.from(1n as unknown as string)), failure(() => Buffer.from(-0 as unknown as string)), failure(() => Buffer.from({} as unknown as string)), failure(() => Buffer.from(new Map() as unknown as string))]);
  show("alloc", [hex(Buffer.alloc(3)), Buffer.alloc(0).length, Buffer.alloc(1.5).length, Buffer.alloc(3).byteOffset, Buffer.alloc(3).buffer.byteLength]);
  show("alloc fill", [hex(Buffer.alloc(3, 257)), hex(Buffer.alloc(3, 1.9)), hex(Buffer.alloc(3, -1)), Buffer.alloc(4, "abc").toString(), hex(Buffer.alloc(3, "é")), hex(Buffer.alloc(3, "")), hex(Buffer.alloc(4, "YQ==", "base64")), Buffer.alloc(5, Buffer.from("xy")).toString(), hex(Buffer.alloc(3, true as unknown as number)), hex(Buffer.alloc(3, undefined))]);
  show("alloc errors", [failure(() => Buffer.alloc("3" as unknown as number)), failure(() => Buffer.alloc(-1)), failure(() => Buffer.alloc(NaN)), failure(() => Buffer.alloc(2 ** 53)), failure(() => Buffer.alloc(-(2 ** 33))), failure(() => Buffer.alloc(3, "zz", "hex")), failure(() => Buffer.alloc(3, "a", "xyz" as BufferEncoding))]);
  show("allocUnsafe shape", [Buffer.allocUnsafe(5).length, Buffer.allocUnsafe(0).length, Buffer.isBuffer(Buffer.allocUnsafe(2)), Buffer.allocUnsafe(3).buffer.byteLength > 3, Buffer.allocUnsafe(40000).buffer.byteLength, Buffer.allocUnsafe(40000).byteOffset]);
  const a = Buffer.allocUnsafe(1);
  const b = Buffer.allocUnsafe(9);
  const c = Buffer.allocUnsafe(8);
  const d = Buffer.allocUnsafe(1);
  show("pool is aligned", [b.byteOffset - a.byteOffset, c.byteOffset - b.byteOffset, d.byteOffset - c.byteOffset, a.byteOffset % 8, a.buffer === d.buffer]);
  const w = Buffer.allocUnsafe(3);
  w[0] = 7;
  w[1] = 300;
  w.fill(1, 2);
  show("allocUnsafe is writable", [w[0], w[1], w[2]]);
  show("allocUnsafe errors", [failure(() => Buffer.allocUnsafe(-1)), failure(() => Buffer.allocUnsafe("a" as unknown as number)), failure(() => Buffer.allocUnsafe(Infinity))]);
  show("allocUnsafeSlow", [Buffer.allocUnsafeSlow(3).buffer.byteLength, Buffer.allocUnsafeSlow(3).byteOffset, failure(() => Buffer.allocUnsafeSlow(-1))]);
  show("isBuffer", [Buffer.isBuffer(Buffer.from("a")), Buffer.isBuffer(new Uint8Array(1)), Buffer.isBuffer("a"), Buffer.isBuffer(null), Buffer.isBuffer(Buffer.from("abc").subarray(1))]);
  const big = Buffer.from("x".repeat(32767));
  const bigger = Buffer.from("x".repeat(32768));
  const wide = Buffer.from("é".repeat(16384));
  show("pooled or not", [big.buffer.byteLength > big.length, bigger.buffer.byteLength, wide.buffer.byteLength, Buffer.from("YWJj".repeat(8192), "base64").buffer.byteLength, Buffer.from("ab".repeat(16384), "hex").buffer.byteLength]);
  show("typeof", [typeof Buffer, typeof Buffer === "function", typeof Uint8Array, typeof atob, typeof btoa]);
  const p = Buffer.from("abcdef");
  const sub = p.subarray(2, 4);
  const sl = p.slice(1, -1);
  sub[0] = 90;
  sl[3] = 91;
  show("subarray and slice are views", [p.toString(), sub.toString(), sl.toString(), Buffer.isBuffer(sub), Buffer.isBuffer(sl), sub.byteOffset - p.byteOffset]);
  show("equals", [p.equals(Buffer.from("abZdef[")), p.equals(Buffer.from("abZde")), Buffer.from("ab").equals(new Uint8Array([97, 98])), failure(() => Buffer.from("ab").equals("ab" as unknown as Buffer)), failure(() => Buffer.from("ab").equals(new Uint32Array(1) as unknown as Buffer))]);
  show("json and string", [JSON.stringify(Buffer.from("ab")), String(Buffer.from("héllo")), "" + Buffer.from("x"), `${Buffer.from("y")}`, JSON.stringify({ b: Buffer.from("a") })]);
  show("indexing", [p[0], p[5], p[6], p.length, p.byteLength, Object.keys(Buffer.from("ab")), Array.from(Buffer.from("ab"))]);
  const q = Buffer.from("abc");
  q[0] = 300;
  q[1] = -1;
  q[2] = 1.9;
  q[5] = 1;
  show("index writes", [hex(q), q.length, Object.keys(q)]);
  let sum = 0;
  for (const byte of Buffer.from("abc")) sum += byte;
  show("for of", sum);
  show("window of a Buffer", [new Uint8Array(copy.buffer, copy.byteOffset, copy.length).length, hex(Buffer.from(shared.buffer, shared.byteOffset, 2)), new Uint8Array(Buffer.from("ab")).length, hex(Buffer.from(new Uint8Array(Buffer.from("héllo")).buffer.slice(0, 3) as ArrayBuffer))]);
  show("btoa atob", [btoa(Buffer.from("hi").toString("latin1")), atob("aGk=")]);
}
