// A class whose name Python's NFKC reads as a keyword (None).
export class Ｎｏｎｅ {
  v = 1;
}
export function probe(): string {
  return JSON.stringify([new Ｎｏｎｅ().v]);
}
