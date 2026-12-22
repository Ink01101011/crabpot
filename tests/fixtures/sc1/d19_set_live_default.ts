export function probe(): string {
  const st = new Set<any>([undefined, 1])
  const [a = (st.add(9), "d"), ...r] = st
  return JSON.stringify([a, r])
}
