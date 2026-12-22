function F() { return new.target === undefined ? 'plain' : 'new'; }
function G() { this.nt = new.target === G; }
export function probe() { return [F(), typeof new F(), new G().nt].join('|'); }
