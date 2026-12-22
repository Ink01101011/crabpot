// Private getters and setters, a getter alone (write throws) and a setter alone (read throws).
class Acc {
  #v = 1
  get #double(): number { return this.#v * 2 }
  set #double(x: number) { this.#v = x / 2 }
  get #ro(): number { return 7 }
  set #wo(x: number) { this.#v = x }
  run(): unknown[] {
    const a = this.#double
    this.#double = 10
    const out: unknown[] = [a, this.#double, this.#ro]
    this.#wo = 3
    out.push(this.#v)
    try { (this as any).#ro = 1 } catch (e) { out.push((e as Error).message) }
    try { out.push((this as any).#wo) } catch (e) { out.push((e as Error).message) }
    return out
  }
}
export function probe(): string {
  return JSON.stringify([new Acc().run(), Object.keys(new Acc())])
}
