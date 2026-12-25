export async function probe() {
  const out: any[] = []; const args = [1, 2]; await null;
  process.nextTick((...a: any[]) => out.push(a), ...args); process.nextTick(() => out.push('z'), ...[]);
  await new Promise((r) => setTimeout(r, 1));
  return JSON.stringify(out);
}
