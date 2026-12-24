class A { min = 2; big(k: number) { return k >= this.min; } cmp(a: number, b: number) { return b - a; } sum(a: number, b: number) { return a + b; } run() { const xs = [1, 3, 2]; return [xs.filter(this.big, this).join(), xs.slice().sort(this.cmp).join(), xs.reduce(this.sum, 0), xs.some(this.big, this), xs.every(this.big, this), xs.find(this.big, this), xs.findIndex(this.big, this)].join('|'); } }
console.log(new A().run());
export {};
