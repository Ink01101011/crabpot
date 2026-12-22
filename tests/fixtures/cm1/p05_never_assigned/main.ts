// A name no code of the class assigns or declares stays refused (never a silent undefined).
class Typo {
  constructor() { this.value = 1 }
  get() { return this.valeu }
}
export function probe(): string {
  return String(new Typo().get())
}
