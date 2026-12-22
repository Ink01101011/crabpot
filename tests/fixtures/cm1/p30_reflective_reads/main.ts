// Own keys of instances whose members were assigned on two paths: keys, entries, values and
// spread follow the assignment order; members assigned later append.
class Pair {
  constructor(first: boolean) {
    if (first) { this.x = 1; this.y = 2 } else { this.y = 2; this.x = 1 }
  }
  more() { this.z = 3; this.x = 9 }
}
export function probe(): string {
  const a = new Pair(true), b = new Pair(false)
  b.more()
  return JSON.stringify([Object.keys(a), Object.keys(b), Object.entries(b), Object.values(b), { ...a }, { ...b }])
}
