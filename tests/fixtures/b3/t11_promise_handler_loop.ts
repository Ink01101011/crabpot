async function leaf(n: number, turns: number): Promise<number> {
  for (let i = 0; i < turns; i += 1) {
    await null;
  }
  return n * 10;
}

// A handler the loser of a race leaves running runs after its iteration ended: each reads its
// own iteration's binding (Python's `lambda` would read the last one).
export async function scenario(): Promise<string> {
  const log: string[] = [];
  for (const x of [1, 2, 3]) {
    const r = await Promise.race([
      leaf(x, 1).then((v) => v + x),
      leaf(x, 4).then((v) => {
        log.push(`block ${v} ${x}`);
        return v;
      }),
    ]);
    log.push(`r ${r}`);
  }
  for (const k of [7, 8]) {
    const r = await Promise.race([leaf(k, 1), leaf(k, 6).then((v) => log.push(`expr ${v + k}`))]);
    log.push(`r2 ${r}`);
  }
  let i = 0;
  while (i < 2) {
    const w = i + 100;
    const r = await Promise.race([leaf(i, 1), leaf(i, 6).then(async (v) => log.push(`async ${v + w}`))]);
    log.push(`r3 ${r}`);
    i += 1;
  }
  await leaf(0, 20);
  return JSON.stringify(log);
}
