function first(): string {
  class Node {
    static kind = 'first';
    who(): string {
      return Node.kind;
    }
  }
  return new Node().who();
}
function second(): string {
  class Node {
    static kind = 'second';
    who(): string {
      return Node.kind + '/' + this.constructor.name;
    }
  }
  return new Node().who();
}
export function probe(): string {
  return `${first()} ${second()}`;
}
