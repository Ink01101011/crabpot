export function probe(): string {
  class Base {
    name: string;
    constructor(name: string) {
      this.name = name;
    }
    hello(): string {
      return 'hi ' + this.name;
    }
  }
  class Derived extends Base {
    constructor() {
      super('derived');
    }
    hello(): string {
      return super.hello() + '!';
    }
  }
  const d = new Derived();
  return `${d.hello()} ${d instanceof Base} ${d instanceof Derived}`;
}
