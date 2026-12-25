export function probe(): string {
  const prefix = 'v';
  class Version {
    text: string;
    constructor(text: string) {
      this.text = text;
    }
    static parse(s: string): Version {
      return new this(prefix + s);
    }
  }
  const v = Version.parse('1.2');
  return `${v.text} ${v instanceof Version}`;
}
