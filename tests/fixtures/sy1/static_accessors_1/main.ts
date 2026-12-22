class C { static get x(): number { return 1 } }
export function probe(): string {
  try { (C as any).x = 5; return 'no throw ' + C.x } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message }
}
