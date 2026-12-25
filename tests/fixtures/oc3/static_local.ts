export function run(n: number) {
  class K { static go(x: any): any { return ['s', n, x]; } go(x: any): any { return ['i', K.go(x)]; } static th(x: any) { return [this === K, x]; } th() { return 't'; } }
  class A { static go(x: any) { return ['A', n, x]; } } class B extends A { go(x: any) { return ['Bi', n, x]; } }
  const F = class { static go(x: any) { return ['F', x]; } go(x: any) { return ['Fi', x]; } };
  return [K.go(1), new K().go(2), K.th(3), new K().th(), B.go(3), new B().go(4), A.go(5), F.go(6), new F().go(7)];
}
export function probe(): string { return JSON.stringify([run(0), run(1)]); }
