// J105-BYX (J105-BYR B4): a stream reader shaped like a host's line framing (`this.buffer.toString('utf8', 0, at)` on a
// Buffer.concat result), plus every range form on a host Buffer.
class Reader {
  buffer: Buffer = Buffer.concat([]);
  push(chunk: Buffer): string[] {
    this.buffer = Buffer.concat([this.buffer, chunk]);
    const out: string[] = [];
    for (;;) {
      const at = this.buffer.indexOf(10);
      if (at < 0) break;
      out.push(this.buffer.toString('utf8', 0, at));
      this.buffer = this.buffer.subarray(at + 1);
    }
    return out;
  }
}
export function probe(): void {
  const b = Buffer.concat([Buffer.from("abcdef"), Buffer.from("gh")]);
  console.log(JSON.stringify([b.toString("utf8", 0, 3), b.toString("hex", 2), b.toString("utf8", 1, 2), b.toString("base64", 1), b.toString(undefined, 2, 4), b.toString("latin1", -5, 100), b.toString("utf8", 6, 2), b.toString("utf8", NaN, 3), b.toString("hex", 1.9, 3.2), b.toString("ucs2", 0, 4)]));
  const e = Buffer.concat([Buffer.from("é€x")]);
  console.log(JSON.stringify([e.toString("utf8", 0, 1), e.toString("utf8", 1, 5), e.toString("utf8", 2)]));
  try { console.log(b.toString("nope", 0, 1)); } catch (x) { const y = x as Error & { code?: string }; console.log("THROW " + y.name + " [" + y.code + "]: " + y.message); }
  const r = new Reader();
  console.log(JSON.stringify(r.push(Buffer.from("ab\ncd"))), JSON.stringify(r.push(Buffer.from("e\n"))));
}
