function run(): any { const { a: [w] } = { a: [['k']] }; const out: any[] = [w]; for (const { a: [z] } of [{ a: [['p']] }]) { out.push(z); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}
