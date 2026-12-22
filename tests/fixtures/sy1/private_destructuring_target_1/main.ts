class C {
  #a = 0; #b = 0;
  set(xs: number[]): number[] { [this.#a, this.#b] = xs; return [this.#a, this.#b] }
}
export function probe(): string { return JSON.stringify(new C().set([1, 2])) }
