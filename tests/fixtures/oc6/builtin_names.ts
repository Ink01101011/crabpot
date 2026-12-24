class M { n = 1; push(k: number) { return this.n + k; } map(k: any, t?: any) { return typeof k + (t === this); } filter(k: number) { return k > this.n; } forEach(k: number) { this.n += k; }
  run() { const xs = [1, 2]; xs.forEach(this.forEach, this); const s = new M(); return [xs.map(this.push, this).join(), this.map(this.push, this), s.map(s.push, 1), [3, 9].filter(this.filter, this).join(), xs.map(this.push.bind(this)).join()].join('|'); }
  bare() { try { return [1].map(this.push).join(); } catch (e: any) { return e.message; } } }
console.log(new M().run(), new M().bare());
export {};
