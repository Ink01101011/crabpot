// A constructor that delegates to a method assigning the members (a version-like class),
// compared field by field, with a member holding an array and one assigned on two paths.
class Version {
  constructor(text: string) {
    this.raw = text
    this.parse(text)
    this.label = this.major + '.' + this.minor
  }
  parse(text: string) {
    const parts = text.split('.')
    this.major = Number(parts[0])
    this.minor = Number(parts[1])
    if (parts.length > 2) { this.extra = parts.slice(2) } else { this.extra = [] }
  }
  compare(other: Version) {
    if (this.major !== other.major) { return this.major < other.major ? -1 : 1 }
    if (this.minor !== other.minor) { return this.minor < other.minor ? -1 : 1 }
    return 0
  }
}
export function probe(): string {
  const a = new Version('1.2.x'), b = new Version('1.10')
  return JSON.stringify([a.compare(b), b.compare(a), a.label, a.extra, b.extra, Object.keys(a)])
}
