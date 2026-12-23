class Defn { constructor() { this.made = true; } }
function build(Cls) { return new Cls(); }
export function probe() { return [build(Defn).made, build(Defn) instanceof Defn].join('|'); }
