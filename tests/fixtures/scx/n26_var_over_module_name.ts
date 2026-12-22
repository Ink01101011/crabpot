const parse = (x: number): string => 'mod' + x
let count = 7
export function probe(): string {
  const r: string[] = []
  r.push(typeof parse + typeof count)
  { var parse = 1; var count = 'c' }
  const read = (): string => String(parse) + count
  parse = 2
  r.push(read())
  r.push(other())
  return r.join(',')
}
function other(): string { return parse(3) + count }
