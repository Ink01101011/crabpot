class BitWriter {
  bytes: number[] = [];
  #cur = 0; #n = 0;
  write(value: number, bits: number) {
    for (let i = bits - 1; i >= 0; i--) {
      this.#cur = (this.#cur << 1) | ((value >>> i) & 1);
      if (++this.#n === 8) { this.bytes.push(this.#cur); this.#cur = this.#n = 0; }
    }
  }
  finish(): Uint8Array {
    if (this.#n) this.bytes.push(this.#cur << (8 - this.#n));
    this.#cur = this.#n = 0;
    return Uint8Array.from(this.bytes);
  }
}
class BitReader {
  pos = 0;
  buf: Uint8Array;
  constructor(buf: Uint8Array) { this.buf = buf; }
  read(bits: number) {
    let v = 0;
    while (bits--) { v = v * 2 + ((this.buf[this.pos >> 3] >> (7 - (this.pos & 7))) & 1); this.pos++; }
    return v;
  }
}
const CRC = new Uint32Array(256).map((_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});
const crc32 = (data: Iterable<number>) => { let c = 0xffffffff; for (const b of data) c = CRC[(c ^ b) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
class Varint {
  static encode(n: bigint): number[] { const out: number[] = []; do { let b = Number(n & 0x7fn); n >>= 7n; if (n) b |= 0x80; out.push(b); } while (n); return out; }
  static decode(bytes: number[]) { return bytes.reduceRight((acc, b) => (acc << 7n) | BigInt(b & 0x7f), 0n); }
}
export function probe() {
  const w = new BitWriter();
  w.write(5, 3); w.write(1023, 10); w.write(0, 1); w.write(0xdeadbeef, 32); w.write(1, 2);
  const buf = w.finish();
  const r = new BitReader(buf);
  const out: unknown[] = [Array.from(buf), [3, 10, 1, 32, 2].map((b) => r.read(b)), r.pos, r.read(8)];
  const text = new TextEncoder().encode('hello, ชา 😀');
  out.push(text.length, crc32(text).toString(16).padStart(8, '0'), new TextDecoder().decode(text.subarray(0, 9)), crc32([]));
  for (const n of [0n, 1n, 127n, 128n, 300n, 2n ** 64n - 1n]) {
    const enc = Varint.encode(n);
    out.push(`${n}:${enc.map((b) => b.toString(16)).join(' ')}:${Varint.decode(enc) === n}`);
  }
  const hex = [...buf].map((b) => b.toString(16).padStart(2, '0')).join('');
  out.push(hex, hex.match(/../g)!.map((h) => parseInt(h, 16)), Buffer.from(buf).toString('base64'), Buffer.from(hex, 'hex').toString('hex') === hex);
  out.push(0x80000000 | 0, -1 >>> 0, 1 << 31, 5 >> -1, ~~'7.9', (2 ** 32 + 3) | 0, Math.clz32(1000), -7 / 2 | 0, (-7) % 5);
  return JSON.stringify(out);
}
