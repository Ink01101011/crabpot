class A { v = 1; }
function pick(): typeof A { return A; }
class C extends pick() {
  peek(): unknown { return (this as any)._js_name; }
}
export function probe(): string { return String(new C().peek()); }
