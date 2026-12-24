export class A { static go(x: any) { return ['A', x]; } static th(x: any) { return [this === (A as any), x]; } static solo(x: any) { return x; } }
