export function probe(): string {
  const out: string[] = []
  const run = (body: (fs: Array<() => any>, gs: Array<() => any>) => () => string): void => {
    const fs: Array<() => any> = []
    const gs: Array<() => any> = []
    const read = body(fs, gs)
    fs.forEach((f) => f())
    gs.forEach((g) => out.push(String(g())))
    out.push(read())
  }
  run((fs, gs) => { const seen: Array<() => any> = []; for (const i of [1, 2]) { let j = i; fs.push(() => { j = 3 }); gs.push(() => j); seen.push(() => j) } return () => seen.map((s) => String(s())).join('') })
  run((fs, gs) => { const seen: Array<() => any> = []; for (const i of [1, 2]) { let j = i; fs.push(() => { j += 3 }); seen.push(() => j) } return () => seen.map((s) => String(s())).join('') })
  run((fs, gs) => { const seen: Array<() => any> = []; for (const i of [1, 2]) { let j = i; fs.push(() => { j++ }); seen.push(() => j) } return () => seen.map((s) => String(s())).join('') })
  run((fs, gs) => { const seen: Array<() => any> = []; for (const i of [1, 2]) { let j = i; fs.push(() => { --j }); seen.push(() => j) } return () => seen.map((s) => String(s())).join('') })
  run((fs, gs) => { const seen: Array<() => any> = []; for (const i of [1, 2]) { let j = i; fs.push(() => { [j] = [3 + i] }); seen.push(() => j) } return () => seen.map((s) => String(s())).join('') })
  run((fs, gs) => { const seen: Array<() => any> = []; let n = 0; while (n < 2) { n++; let j = n; fs.push(() => { j = 3 * n }); seen.push(() => j) } return () => seen.map((s) => String(s())).join('') })
  run((fs, gs) => { const seen: Array<() => any> = []; for (let i = 0; i < 2; i++) { fs.push(() => { i = 3 }); seen.push(() => i) } return () => seen.map((s) => String(s())).join('') })
  run((fs, gs) => { const seen: Array<() => any> = []; for (const i of [1, 2]) { let j = i; fs.push(() => { const h = (): void => { j = 7 }; h() }); seen.push(() => j) } return () => seen.map((s) => String(s())).join('') })
  run((fs, gs) => { const seen: Array<() => any> = []; for (const i of [1, 2]) { let j = i; fs.push(() => j = 9); seen.push(() => j) } return () => seen.map((s) => String(s())).join('') })
  run((fs, gs) => { for (const i of [1, 2]) { let j = i; fs.push(() => { j = 3 }); gs.push(() => { j += 1; return j }) } return () => 'x' })
  return out.join(' / ')
}
