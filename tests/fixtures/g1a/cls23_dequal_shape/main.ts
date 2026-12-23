function dq(foo: any, bar: any): boolean {
  let ctor, len;
  if (foo === bar) return true;
  if (foo && bar && (ctor = foo.constructor) === bar.constructor) {
    if (ctor === Date) return foo.getTime() === bar.getTime();
    if (!ctor || typeof foo === 'object') {
      len = 0;
      for (ctor in foo) {
        if (Object.prototype.hasOwnProperty.call(foo, ctor) && ++len && !Object.prototype.hasOwnProperty.call(bar, ctor)) return false;
        if (!(ctor in bar) || !dq(foo[ctor], bar[ctor])) return false;
      }
      return Object.keys(bar).length === len;
    }
  }
  return foo !== foo && bar !== bar;
}
export function probe(): string {
  class Test {
    value: number;
    constructor(num: number = 123) {
      this.value = num;
    }
  }
  class Twin {
    value = 123;
  }
  return [dq(new Test(456), new Test(456)), dq(new Test(123), new Test()), dq(new Test(), new Twin()), dq(new Test(1), new Test(2))].join(' ');
}
