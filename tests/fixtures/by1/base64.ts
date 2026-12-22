// J105-BY1: Uint8Array.fromBase64 / toBase64 (Node 26's), TextEncoder and TextDecoder. Compared with Node v26.13.0's
// output (base64.node.stdout.txt).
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

const dec = (s: string, o?: { alphabet?: "base64" | "base64url"; lastChunkHandling?: "loose" | "strict" | "stop-before-partial" }): string => {
  try {
    return Array.from(Uint8Array.fromBase64(s, o)).join(",");
  } catch (e) {
    return (e as Error).name + ": " + (e as Error).message;
  }
};

export function probe(): void {
  show("fromBase64", [dec("YWJj"), dec("YQ"), dec("YQ=="), dec(" Y W J j\n"), dec(""), dec("YR==")]);
  show("fromBase64 errors", [dec("Y!Q="), dec("_-8="), dec("Y"), dec("YQ="), dec("YQ==="), dec("YQ==YQ==")]);
  show("alphabets", [dec("_-8", { alphabet: "base64url" }), dec("/+8", { alphabet: "base64url" }), dec("YQ", { alphabet: "x" as "base64" })]);
  show("last chunk", [dec("YQ", { lastChunkHandling: "strict" }), dec("YQ==", { lastChunkHandling: "strict" }), dec("YR==", { lastChunkHandling: "strict" }), dec("YWJjYQ", { lastChunkHandling: "stop-before-partial" }), dec("YWJjYQ==", { lastChunkHandling: "stop-before-partial" }), dec("YQ", { lastChunkHandling: "x" as "loose" })]);
  show("fromBase64 arguments", [failure(() => Uint8Array.fromBase64(5 as unknown as string)), failure(() => Uint8Array.fromBase64("YQ==", null as unknown as undefined)), failure(() => Uint8Array.fromBase64("YQ==", 5 as unknown as undefined)), dec("YQ==", undefined)]);
  const u = Uint8Array.fromBase64("+//+AQ==");
  show("toBase64", [u.toBase64(), u.toBase64({ alphabet: "base64url" }), Uint8Array.fromBase64("YQ==").toBase64({ omitPadding: true }), Uint8Array.fromBase64("").toBase64(), failure(() => u.toBase64({ alphabet: "x" as "base64" })), failure(() => u.toBase64(5 as unknown as undefined))]);
  show("types", [typeof u.toBase64, typeof (new Uint32Array(1) as unknown as { toBase64?: unknown }).toBase64, Buffer.isBuffer(u), Buffer.from(u).toBase64(), typeof Uint8Array.fromBase64]);
  const e = new TextEncoder();
  show("TextEncoder", [e.encoding, Array.from(e.encode("héllo €")), Array.from(e.encode("😄")), Array.from(e.encode("\ud800")), Array.from(e.encode("a\udc00")), e.encode("").length, e.encode().length, Array.from(e.encode(12 as unknown as string))]);
  const room = new Uint8Array(5);
  const r = e.encodeInto("a€b", room);
  const tight = new Uint8Array(3);
  const r2 = e.encodeInto("a€b", tight);
  const astral = new Uint8Array(8);
  const r3 = e.encodeInto("😄x", astral);
  show("encodeInto", [r.read, r.written, Array.from(room), r2.read, r2.written, Array.from(tight), r3.read, r3.written, Array.from(astral)]);
  show("encodeInto errors", [failure(() => e.encodeInto(1 as unknown as string, new Uint8Array(1))), failure(() => e.encodeInto("a", [] as unknown as Uint8Array))]);
  const d = new TextDecoder();
  const bom = new Uint8Array([0xef, 0xbb, 0xbf, 0x41]);
  const keep = new TextDecoder("utf-8", { ignoreBOM: true });
  show("TextDecoder", [d.decode(new Uint8Array([104, 195, 169])), d.encoding, d.fatal, d.ignoreBOM, JSON.stringify(d.decode(bom)), JSON.stringify(keep.decode(bom)), keep.ignoreBOM, JSON.stringify(d.decode(new Uint8Array([0xff, 0x41, 0xc3, 0x28, 0xe2, 0x82]))), d.decode(), d.decode(undefined)]);
  const buf = new Uint8Array([97, 98, 99]).buffer;
  show("decode inputs", [d.decode(buf), d.decode(new DataView(buf, 1, 1)), d.decode(Buffer.from("xyz")), d.decode(new Uint8Array(buf, 1))]);
  const fatal = new TextDecoder("utf-8", { fatal: true });
  show("fatal", [fatal.fatal, fatal.decode(new Uint8Array([97])), failure(() => fatal.decode(new Uint8Array([0xff])))]);
  const u16 = new TextDecoder("utf-16le");
  show("utf-16le", [u16.encoding, u16.decode(new Uint8Array([0x3d, 0xd8, 0x04, 0xde, 0x41, 0x00])), JSON.stringify(u16.decode(new Uint8Array([0x41, 0x00, 0x42]))), JSON.stringify(u16.decode(new Uint8Array([0x3d, 0xd8, 0x41, 0x00]))), JSON.stringify(u16.decode(new Uint8Array([0xff, 0xfe, 0x41, 0x00])))]);
  show("labels", ["utf-8", "UTF8", " utf-8 ", "unicode-1-1-utf-8", "utf-16le", "UTF-16", "ucs-2", "unicode"].map((l) => new TextDecoder(l).encoding));
  const bad: string[] = [];
  for (const v of ["abc", 5, null, [1]]) {
    try {
      d.decode(v as unknown as Uint8Array);
      bad.push("none");
    } catch (err) {
      bad.push((err as Error).name + " [" + (err as Error & { code?: string }).code + "]: " + (err as Error).message);
    }
  }
  show("decode bad input", bad);
  show("conversions", [String(e), String(d), Object.keys(e), JSON.stringify(d)]);
}
