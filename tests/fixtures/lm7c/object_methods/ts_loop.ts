function run(): any { const xs: any[] = [1, 255, { toString: (k: any) => 'x' + k }, 'q']; const out: any[] = []; for (const x of xs) out.push(x.toString(16)); return [out, xs.map((x) => x.toString(16))]; }
export function probe(): string {
  return JSON.stringify(run());
}
