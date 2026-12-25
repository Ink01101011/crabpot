export class Shape {
  tag: string;
  constructor(tag: string, extra?: string) { this.tag = tag + (extra === undefined ? '' : extra); }
  get loud(): string { return this.tag.toUpperCase(); }
  name2(a: any, b: any): string { return this.tag + String(a) + String(b); }
  free(a: any): string { return 'free' + String(a); }
  static of(a: any, b: any): Shape { return new Shape(String(a), String(b)); }
}
export class Square extends Shape {
  constructor(tag: string) { super(tag, '#'); }
  name2(a: any, b: any): string { return 'sq' + super.name2(a, b); }
}
export class Job {
  tag = 'j';
  async wait(a: any, b: any): Promise<string> { await null; return this.tag + String(a) + String(b); }
}
export class Dflt { x: any; constructor(a: any, b: any = 1, c?: any) { this.x = [a, b, c].map(String).join(','); } static make(a: any): any { return new Dflt(a); } }
export class Lone { v = 'lone'; first(): string { return this.v; } store(x: any): void { this.v = x; } pure(a: any, b: any): string { return String(a) + b; } }
