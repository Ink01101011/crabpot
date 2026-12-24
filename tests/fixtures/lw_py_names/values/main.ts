const show = (f: () => any): void => { try { console.log(f()); } catch (e: any) { console.log(e.name, e.message); } };
const $ = [0, 'c'];
const $Reg = [1, 'c'];
const None = [2, 'c'];
const match = [3, 'c'];
const type = [4, 'c'];
const len = [5, 'c'];
const TimeoutError = [6, 'c'];
const self = [7, 'c'];
const JsObject = [8, 'c'];
const ClassVar = [9, 'c'];
const _Node = [10, 'c'];
const __x = [11, 'c'];
const __all__ = [12, 'c'];
const ﬁx = [13, 'c'];
const ゛x = [14, 'c'];
const x‍y = [15, 'c'];
const คำ = [16, 'c'];
const 𞓐 = [17, 'c'];
const js_get = [18, 'c'];
const mypyc_attr = [19, 'c'];
const JS_UNDEFINED = [20, 'c'];
const __name__ = [21, 'c'];
const __class__ = [22, 'c'];
const __debug__ = [23, 'c'];
class Q { all() { return [$[0], $Reg[0], None[0], match[0], type[0], len[0], TimeoutError[0], self[0], JsObject[0], ClassVar[0], _Node[0], __x[0], __all__[0], ﬁx[0], ゛x[0], x‍y[0], คำ[0], 𞓐[0], js_get[0], mypyc_attr[0], JS_UNDEFINED[0], __name__[0], __class__[0], __debug__[0]]; } }
show(() => new Q().all());
function params($: number, $Reg: number, None: number, match: number, type: number, len: number, TimeoutError: number, self: number, JsObject: number, ClassVar: number, _Node: number, __x: number, __all__: number, ﬁx: number, ゛x: number, x‍y: number, คำ: number, 𞓐: number, js_get: number, mypyc_attr: number, JS_UNDEFINED: number, __name__: number, __class__: number, __debug__: number) { const g = () => $ + $Reg + None + match + type + len + TimeoutError + self + JsObject + ClassVar + _Node + __x + __all__ + ﬁx + ゛x + x‍y + คำ + 𞓐 + js_get + mypyc_attr + JS_UNDEFINED + __name__ + __class__ + __debug__; return [g(), typeof __x, [1, 2].length]; }
show(() => params(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23));
function rest(__x: number, ...$: number[]) { let x‍y = 0; ゛x: for (const __y of $) { for (const js_get of [1, 2]) { if (js_get === 2) continue ゛x; if (__y > 3) break ゛x; x‍y += __y + __x; } } return x‍y; }
show(() => rest(1, 2, 3, 4, 5));
function loop() { const fs: any[] = []; for (let __i = 0; __i < 3; __i++) { fs.push(() => __i); } try { throw new Error('t'); } catch ($: any) { fs.push(() => $.message); } return fs.map((f) => f()); }
show(() => loop());
