// Row B: JSON.stringify drops a symbol value in an object and writes null in an array.
export function probe(): string {
  const s = Symbol('a')
  return JSON.stringify([{ a: s, b: 1 }, [s]])
}
