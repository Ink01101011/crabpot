class Test {
  kind(): string {
    return 'module';
  }
}
function local(): string {
  class Test {
    kind(): string {
      return 'local';
    }
  }
  return new Test().kind();
}
export function probe(): string {
  return `${local()} ${new Test().kind()} ${local()}`;
}
