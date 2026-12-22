export function probe(): string {
  let i = 99
  let res = ""
  for (let i = 0; i < 3; ++i) { res += i }
  for (const i of [7, 8]) { res += "." + i }
  return res + "|" + i
}
