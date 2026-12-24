class A { n = 1; f = function (this: any, k: number) { return this.n + k; }; h: any; constructor() { this.h = this.f.bind(this); } run() { return [1].map(this.f, this).join() + [2].map(this.h).join(); } }
console.log(new A().run());
export {};
