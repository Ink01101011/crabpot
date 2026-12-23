export function probe(): string {
  const greeting = 'hey';
  const Greeter = class {
    greet(who: string): string {
      return `${greeting} ${who}`;
    }
  };
  const g = new Greeter();
  return `${g.greet('you')} ${Greeter.name} ${g instanceof Greeter}`;
}
