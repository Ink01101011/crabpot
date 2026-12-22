class B extends Error { run(): string { return 'inst' } }
class S extends B { static run = 'static' }
export function probe(): string {
  try { return JSON.stringify([S.run, new S().run()]) } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message }
}
