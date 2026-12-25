export function probe(): string {
  const made: any[] = [];
  for (let i = 0; i < 3; i++) {
    class Step {
      at = i;
    }
    made.push(new Step());
  }
  return made.map((s) => s.at).join(',') + ' ' + (made[0].constructor === made[1].constructor);
}
