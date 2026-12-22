class C {
  static run = 'static'
  run(): string { return 'instance' }
}
export function probe(): string {
  try { return JSON.stringify([new C().run(), C.run]) } catch (e) { return 'THROW ' + (e as Error).message }
}
