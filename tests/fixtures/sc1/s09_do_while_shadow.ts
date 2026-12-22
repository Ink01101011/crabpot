export function probe(text: string = "ab  \n  "): string {
  let i = text.length
  let cc = text.charCodeAt(0)
  let nl = i
  do {
    let i = nl - 1
    let cc = text.charCodeAt(i)
    if (cc === 32) nl = i
    else break
  } while (true)
  return [i, cc, nl].join(",")
}
