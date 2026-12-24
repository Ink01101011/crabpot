export class A { static tag = 'a'; static solo(x: any): any { return ['A', x]; } static me(x: any): any { return [this.tag, x]; } }
export class E extends A { static tag = 'e'; static solo: any = function (this: any, x: any): any { return [this.tag, x]; }; }
