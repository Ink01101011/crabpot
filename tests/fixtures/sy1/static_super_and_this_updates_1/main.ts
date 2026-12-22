class B extends Error { static x = 1; static get g(): number { return 5 } }
class S extends B { static y = super.x + 1 }
export function probe(): string {
  return JSON.stringify([S.y, S.x])
}
