export function probe(): string {
  const made: any[] = [];
  for (const word of ['x', 'y', 'z']) {
    class Item {
      word(): string {
        return word;
      }
    }
    made.push(Item);
  }
  const words = made.map((C) => new C().word()).join('');
  return `${words} ${made[0] === made[1]} ${new made[2]() instanceof made[0]}`;
}
