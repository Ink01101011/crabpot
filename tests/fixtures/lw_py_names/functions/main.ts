import { $, $Reg, None, match, type, len, TimeoutError, self, JsObject, ClassVar, _Node, __x, __all__, ﬁx, ゛x, x‍y, คำ, 𞓐, js_get, mypyc_attr, JS_UNDEFINED, __name__, __class__, __debug__ } from './lib.ts';
import * as F from './lib.ts';
const show = (f: () => any): void => { try { console.log(f()); } catch (e: any) { console.log(e.name, e.message); } };
class Q { all() { return [$(2), $Reg(2), None(2), match(2), type(2), len(2), TimeoutError(2), self(2), JsObject(2), ClassVar(2), _Node(2), __x(2), __all__(2), ﬁx(2), ゛x(2), x‍y(2), คำ(2), 𞓐(2), js_get(2), mypyc_attr(2), JS_UNDEFINED(2), __name__(2), __class__(2), __debug__(2)]; } }
show(() => new Q().all());
show(() => Object.keys(F));
show(() => [F.$(1), F.__x(1), F.js_get(1)]);
