class Mode { static in = 'inside'; static from = 3; static async: boolean = true; }
export function probe(): string {
  Mode.from += 1;
  return JSON.stringify([Mode.in, Mode.from, Mode.async]);
}
