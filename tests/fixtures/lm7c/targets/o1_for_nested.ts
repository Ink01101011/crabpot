function run(): any { const out: any[] = []; for (const [[w]] of [[['a']], [['b']]]) { out.push(w); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}
