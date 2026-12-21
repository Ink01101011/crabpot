// J105-VR3: ArrayBuffer, ArrayBuffer.isView and DataView, the way dequal reads bytes (getInt8 over a DataView of
// each buffer). Printed with console.log so the bytes compare exactly with Node v26.13.0's (dataview.node.stdout.txt).
function show(label: string, value: unknown): void {
  console.log(label + " " + JSON.stringify(value));
}

function sameBytes(a: ArrayBuffer, b: ArrayBuffer): boolean {
  if (a.byteLength !== b.byteLength) return false;
  const x = new DataView(a);
  const y = new DataView(b);
  // dequal writes `while (len-- && ...)`, an update used as a value the lowering refuses (not this job's).
  for (let i = a.byteLength - 1; i >= 0; i--) {
    if (x.getInt8(i) !== y.getInt8(i)) return false;
  }
  return true;
}

function failure(f: () => unknown): string {
  try {
    return "no error: " + String(f());
  } catch (e) {
    return (e as Error).name + ": " + (e as Error).message;
  }
}

export function probe(): void {
  const a = new ArrayBuffer(4);
  const b = new ArrayBuffer(4);
  new Uint8Array(a).set([1, 2, 3, 200]);
  new Uint8Array(b).set([1, 2, 3, 200]);
  show("same bytes", [sameBytes(a, b), sameBytes(a, new ArrayBuffer(4)), sameBytes(a, new ArrayBuffer(3))]);
  show("isView", [ArrayBuffer.isView(new Uint8Array(a)), ArrayBuffer.isView(new DataView(a)), ArrayBuffer.isView(a), ArrayBuffer.isView([1])]);
  const d = new DataView(a, 1, 3);
  show("window", [d.byteOffset, d.byteLength, d.getUint8(0), d.getInt8(2), d.getUint16(0), d.getUint16(0, true)]);
  const w = new DataView(new ArrayBuffer(8));
  w.setUint32(0, 0xdeadbeef);
  w.setInt32(4, -2, true);
  show("writes", Array.from(new Uint8Array(w.buffer)));
  show("reads", [w.getUint32(0), w.getInt32(0), w.getInt32(4, true), w.getUint32(4, true), w.getInt16(6, true)]);
  const copy = a.slice(1, 3);
  new Uint8Array(copy)[0] = 99;
  show("slice copies", [Array.from(new Uint8Array(a)), Array.from(new Uint8Array(copy)), copy.byteLength]);
  show("errors", [
    failure(() => new ArrayBuffer(-1)),
    failure(() => new DataView(a, 5)),
    failure(() => new DataView(a, 1, 4)),
    failure(() => new DataView([] as unknown as ArrayBuffer)),
    failure(() => d.getUint16(2)),
    failure(() => d.getInt8(-1)),
  ]);
  show("text", [String(a), String(d), JSON.stringify([a, d]), Object.keys(d)]);
}
