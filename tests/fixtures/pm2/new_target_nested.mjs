function F() { const inner = () => new.target === F; this.viaArrow = inner(); this.direct = new.target === F; }
function G() { return { nt: new.target }; }
export function probe() { const f = new F(); const o = { m: G }; return [f.viaArrow, f.direct, o.m().nt === undefined, G().nt === undefined].join('|'); }
