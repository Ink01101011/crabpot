// `typeof` of a name only an ambient namespace binds, from a function declared before it.
function kind(): string {
  return typeof Amb
}
declare namespace Amb {
  function go(): void
}
export function probe(): string {
  return kind()
}
