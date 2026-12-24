// Classes whose names Python cannot spell, reads as something else, or finds in the runtime (J105-LMF7).
export class $ { v: number; static n = 0; constructor(v: number) { this.v = v; } get() { return [this.v, $.n, $.name]; } static of(v: number) { return new $(v); } }
export class $Reg { v: number; static n = 1; constructor(v: number) { this.v = v; } get() { return [this.v, $Reg.n, $Reg.name]; } static of(v: number) { return new $Reg(v); } }
export class None { v: number; static n = 2; constructor(v: number) { this.v = v; } get() { return [this.v, None.n, None.name]; } static of(v: number) { return new None(v); } }
export class match { v: number; static n = 3; constructor(v: number) { this.v = v; } get() { return [this.v, match.n, match.name]; } static of(v: number) { return new match(v); } }
export class type { v: number; static n = 4; constructor(v: number) { this.v = v; } get() { return [this.v, type.n, type.name]; } static of(v: number) { return new type(v); } }
export class len { v: number; static n = 5; constructor(v: number) { this.v = v; } get() { return [this.v, len.n, len.name]; } static of(v: number) { return new len(v); } }
export class TimeoutError { v: number; static n = 6; constructor(v: number) { this.v = v; } get() { return [this.v, TimeoutError.n, TimeoutError.name]; } static of(v: number) { return new TimeoutError(v); } }
export class self { v: number; static n = 7; constructor(v: number) { this.v = v; } get() { return [this.v, self.n, self.name]; } static of(v: number) { return new self(v); } }
export class JsObject { v: number; static n = 8; constructor(v: number) { this.v = v; } get() { return [this.v, JsObject.n, JsObject.name]; } static of(v: number) { return new JsObject(v); } }
export class ClassVar { v: number; static n = 9; constructor(v: number) { this.v = v; } get() { return [this.v, ClassVar.n, ClassVar.name]; } static of(v: number) { return new ClassVar(v); } }
export class _Node { v: number; static n = 10; constructor(v: number) { this.v = v; } get() { return [this.v, _Node.n, _Node.name]; } static of(v: number) { return new _Node(v); } }
export class __x { v: number; static n = 11; constructor(v: number) { this.v = v; } get() { return [this.v, __x.n, __x.name]; } static of(v: number) { return new __x(v); } }
export class __all__ { v: number; static n = 12; constructor(v: number) { this.v = v; } get() { return [this.v, __all__.n, __all__.name]; } static of(v: number) { return new __all__(v); } }
export class \u0041bc { v: number; static n = 13; constructor(v: number) { this.v = v; } get() { return [this.v, \u0041bc.n, \u0041bc.name]; } static of(v: number) { return new \u0041bc(v); } }
export class ﬁx { v: number; static n = 14; constructor(v: number) { this.v = v; } get() { return [this.v, ﬁx.n, ﬁx.name]; } static of(v: number) { return new ﬁx(v); } }
export class ゛x { v: number; static n = 15; constructor(v: number) { this.v = v; } get() { return [this.v, ゛x.n, ゛x.name]; } static of(v: number) { return new ゛x(v); } }
export class x‍y { v: number; static n = 16; constructor(v: number) { this.v = v; } get() { return [this.v, x‍y.n, x‍y.name]; } static of(v: number) { return new x‍y(v); } }
export class คำ { v: number; static n = 17; constructor(v: number) { this.v = v; } get() { return [this.v, คำ.n, คำ.name]; } static of(v: number) { return new คำ(v); } }
export class 𞓐 { v: number; static n = 18; constructor(v: number) { this.v = v; } get() { return [this.v, 𞓐.n, 𞓐.name]; } static of(v: number) { return new 𞓐(v); } }
export class Sub extends $Reg { get() { return super.get().concat([9]); } }
export class Maker { mk() { return [new $(1), new len(2), new _Node(3), new __x(4), new self(5)]; } sizes(xs: number[]) { return xs.length + String(xs).length; } }
export { $Reg as Again, None as $Other };
