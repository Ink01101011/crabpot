const make = (label: string) => {
  class Named {
    label: string;
    constructor() {
      this.label = label;
    }
    shout(): string {
      return this.label.toUpperCase();
    }
  }
  return new Named().shout();
};
export function probe(): string {
  return make('hi');
}
