// J105-NGX (NGR L1): process.stdout.write / process.stderr.write as a whole statement: a string's UTF-8 (a lone
// surrogate as U+FFFD), a Uint8Array's bytes, in order with console.log; Node's TypeErrors for null
// and any other chunk.
export function probe(): void {
  process.stdout.write('a');
  process.stdout.write('b\n');
  console.log('c');
  process.stderr.write('e\n');
  process.stdout.write('\ud800|\u00e9|\u{1F600}\n');
  process.stdout.write(new Uint8Array([104, 105, 10]) as any);
  process.stdout.write('');
  for (const v of [1, undefined, null, {}, [1], true, Symbol('s'), 1.5, -0, NaN, 1e21]) {
    try {
      process.stdout.write(v as any);
    } catch (e) {
      console.log((e as any).code, (e as Error).name, (e as Error).message);
    }
  }
}
