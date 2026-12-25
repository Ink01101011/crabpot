function run(): any { const xs: [string][] = [['ab'], ['cd']]; const out: any[] = []; for (const [w] of xs) { out.push(w.toUpperCase(), w.charCodeAt(0)); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}
