// A field holding a function, called through the private name (this = the instance).
class Hooks {
  #onTag: ((t: string) => string) | undefined
  #log: string[] = []
  constructor(f?: (t: string) => string) { this.#onTag = f }
  run(t: string): string {
    if (this.#onTag) {
      this.#log.push(this.#onTag(t))
      this.#onTag = undefined
    }
    return this.#log.join(',') + '|' + String(this.#onTag)
  }
  bad(): string {
    try { return (this as any).#log() } catch (e) { return (e as Error).name + ': ' + (e as Error).message }
  }
}
export function probe(): string {
  const h = new Hooks(t => t + '!')
  return JSON.stringify([h.run('a'), h.run('b'), h.bad()])
}
