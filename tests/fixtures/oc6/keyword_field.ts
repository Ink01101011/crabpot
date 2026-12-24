class K {
  from = 1; n = 1; class = 2;
  set() { this.from = 1; }
  setSum() { this.class = 1 + 2; }
  get() { return this.from; }
  both() { this.class = this.from; }
  plain() { this.n = 1; }
  inc() { this.from++; }
}
const bare = (o: any, k: string) => { const h = o[k]; try { h(); } catch (e: any) { return e.message; } };
for (const k of ['set', 'setSum', 'get', 'both', 'plain', 'inc']) console.log(k, bare(new K(), k));
export {};
