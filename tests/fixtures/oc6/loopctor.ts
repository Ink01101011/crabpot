class A { t = 0; constructor() { this.add = this.add.bind(this); } add(k: number) { this.t += k; } run() { for (let i = 0; i < 5; i++) this.add(i); return this.t; } }
const a = new A(); console.log(a.run()); [1, 2].forEach(a.add); console.log(a.t);
export {};
