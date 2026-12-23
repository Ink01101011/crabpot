export function probe(): string {
  class Thing {
    toString(): string {
      return 'a thing';
    }
  }
  return `${Thing.name} ${String(new Thing())} ${typeof Thing}`;
}
