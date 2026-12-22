export function probe(): string {
  const r: string[] = []
  const show = (fs: Array<() => any>): void => { r.push(JSON.stringify(fs.map((f) => f()))) }
  {
    const fns: Array<() => number> = []
    for (const v of [1, 2]) { let last = 0; const u = (last = v * 2); fns.push(() => last + u) }
    show(fns)
  }
  { const fs: Array<() => any> = []; for (const a of [1, 2]) { let x = a; fs.push(() => { x = x + 1; return x }) } show(fs); show(fs) }
  { const fs: Array<() => any> = []; for (const a of [1, 2]) { let x = a; fs.push(() => x); x = x + 1 } show(fs) }
  { const fs: Array<() => any> = []; for (const a of [1, 2]) { let q = a; for (const b of [1]) { fs.push(() => q + b) } q = 9 } show(fs) }
  { const fs: Array<() => any> = []; for (let i = 0; i < 2; i++) { fs.push(() => i); i += 1 } show(fs) }
  { const fs: Array<() => any> = []; for (const a of [1]) { try { throw new Error('e') } catch (e) { fs.push(() => String(e) + a) } } show(fs) }
  { const fs: Array<() => any> = []; for (let i = 0; i < 6; i++) { fs.push(() => i); i += 1 } show(fs) }
  { const fs: Array<() => any> = []; for (let i = 0; i < 20; i++) { for (let k = 0; k < 2; k++) { fs.push(() => i); i += 1 } } show(fs) }
  { const fs: Array<() => number> = []; for (let k = 0; k < 2; k++) { { let v = k; fs.push(() => v); v += 1 } { const v = 2; fs.push(() => v) } } show(fs) }
  { const fs: Array<() => number> = []; for (let k = 0; k < 2; k++) { { const v = k; fs.push(() => v) } { let v = 0; fs.push(() => { v = 3; return v }) } } show(fs); show(fs) }
  return r.join(' / ')
}
