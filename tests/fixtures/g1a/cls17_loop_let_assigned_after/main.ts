export function probe(): string {
  const made: any[] = [];
  for (const w of ['a', 'b']) {
    let label = w;
    class Tag {
      text(): string {
        return label;
      }
    }
    label = label + '!';
    made.push(new Tag());
  }
  return made.map((t) => t.text()).join(' ');
}
