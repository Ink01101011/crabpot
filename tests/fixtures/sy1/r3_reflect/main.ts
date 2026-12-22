// Private fields are invisible to every reflective read.
class Rec {
  pub = 1
  #secret = 's'
  #other: number
  late: number
  constructor() { this.#other = 2; this.late = 3 }
  get both(): string { return this.#secret + this.#other }
}
export function probe(): string {
  const r = new Rec()
  const keys: string[] = []
  for (const k in r) keys.push(k)
  return JSON.stringify([Object.keys(r), keys, Object.entries(r), { ...r }, Object.assign({}, { ...r }),
    'secret' in r, '#secret' in r, (r as any)['#secret'] === undefined, r.both])
}
