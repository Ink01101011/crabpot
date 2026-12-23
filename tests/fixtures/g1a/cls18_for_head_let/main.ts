export function probe(): string {
  const made: any[] = [];
  for (let i = 0; i < 3; i++) {
    class At {
      at(): number {
        return i * 10;
      }
    }
    made.push(new At());
  }
  return made.map((t) => t.at()).join(',');
}
