// A static block's locals are its own; a module `let` it assigns is the module's.
let seen = 0
const x = 'module'
class Reg {
  static names: string[] = []
  static {
    const y = 'block'
    let i = 0
    while (i < 3) { this.names.push(y + i); i++ }
    seen = this.names.length
  }
}
export function probe(): string {
  return JSON.stringify([Reg.names, seen, x])
}
