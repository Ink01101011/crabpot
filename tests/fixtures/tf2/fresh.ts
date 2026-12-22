// J105-TF2X row 4: a reflective write whose receiver is bound only to a function, an arrow, a class or a `new`
// result is never an object literal of the unit: no rule P.3 fallback, and every literal stays a plain dict.
class Box { v = 1; }
export function arrowProps(): any[] { const g = (x: number): number => x * 2; Object.defineProperty(g, "tag", { value: "t" }); return [(g as any).tag, g(3), Object.keys(g).length]; }
export function fnProps(): any[] { const g = function (x: number): number { return x + 1; }; Object.defineProperties(g, { a: { value: 1, enumerable: true }, b: { get: () => 7 } }); return [(g as any).a, (g as any).b, g(1)]; }
export function newProps(): any[] { const b = new Box(); Object.defineProperty(b, "h", { value: 5, enumerable: false }); return [(b as any).h, Object.keys(b), JSON.stringify(b)]; }
export function literalStaysPlain(): any[] { const p: any = { a: 1 }; p.b = 2; return [Object.keys(p), JSON.stringify(p)]; }
export function literalDefined(): any[] { const o: any = { a: 1 }; Object.defineProperty(o, "h", { value: 3 }); return [Object.keys(o), o.h, JSON.stringify(o)]; }
export function reassignedToLiteral(): any[] { let g: any = () => 1; g = { a: 1 }; Object.defineProperty(g, "h", { value: 3 }); return [Object.keys(g), g.h]; }
