// A type-only `declare namespace` merged with a class of the same name: erased.
export declare namespace Doc {
  interface Parsed extends Doc {
    range: number[]
  }
  type Kind = 'a' | 'b'
}
export class Doc {
  kind: Doc.Kind = 'a'
}
declare namespace Types {
  export interface Props { version: 1 }
  export type Input = string
}
export function probe(): string {
  const d = new Doc()
  const p: Types.Props = { version: 1 }
  return JSON.stringify([d.kind, p.version, Object.keys(d)])
}
