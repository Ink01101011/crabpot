class A { n = 1; ok(v: number) { console.log(this.n + v); } arrow = (v: number) => { console.log('arrow', this.n + v); }; run() { return Promise.resolve(3).then(this.ok.bind(this)).then(() => Promise.resolve(4).then(this.arrow)); } }
new A().run().then(() => console.log('done'));
export {};
