function run(): any { const out: any[] = []; for (const [w] of [['a']]) { out.push(w); } for (const [w] of [[3], [4]]) { out.push(w); } for (const w of [[5]]) { out.push(w); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}
