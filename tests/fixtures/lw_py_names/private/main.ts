const show = (f: () => any): void => { try { console.log(f()); } catch (e: any) { console.log(e.name, e.message); } };
class $ { v = 0; me() { return [$.name, this.v]; } twin() { return new $(); } }
class $Reg { v = 1; me() { return [$Reg.name, this.v]; } twin() { return new $Reg(); } }
class None { v = 2; me() { return [None.name, this.v]; } twin() { return new None(); } }
class match { v = 3; me() { return [match.name, this.v]; } twin() { return new match(); } }
class type { v = 4; me() { return [type.name, this.v]; } twin() { return new type(); } }
class len { v = 5; me() { return [len.name, this.v]; } twin() { return new len(); } }
class TimeoutError { v = 6; me() { return [TimeoutError.name, this.v]; } twin() { return new TimeoutError(); } }
class self { v = 7; me() { return [self.name, this.v]; } twin() { return new self(); } }
class JsObject { v = 8; me() { return [JsObject.name, this.v]; } twin() { return new JsObject(); } }
class ClassVar { v = 9; me() { return [ClassVar.name, this.v]; } twin() { return new ClassVar(); } }
class _Node { v = 10; me() { return [_Node.name, this.v]; } twin() { return new _Node(); } }
class __x { v = 11; me() { return [__x.name, this.v]; } twin() { return new __x(); } }
class __all__ { v = 12; me() { return [__all__.name, this.v]; } twin() { return new __all__(); } }
class \u0041bc { v = 13; me() { return [\u0041bc.name, this.v]; } twin() { return new \u0041bc(); } }
class ﬁx { v = 14; me() { return [ﬁx.name, this.v]; } twin() { return new ﬁx(); } }
class ゛x { v = 15; me() { return [゛x.name, this.v]; } twin() { return new ゛x(); } }
class x‍y { v = 16; me() { return [x‍y.name, this.v]; } twin() { return new x‍y(); } }
class คำ { v = 17; me() { return [คำ.name, this.v]; } twin() { return new คำ(); } }
class 𞓐 { v = 18; me() { return [𞓐.name, this.v]; } twin() { return new 𞓐(); } }
class Q { all() { return [new $().me(), new $Reg().me(), new None().me(), new match().me(), new type().me(), new len().me(), new TimeoutError().me(), new self().me(), new JsObject().me(), new ClassVar().me(), new _Node().me(), new __x().me(), new __all__().me(), new \u0041bc().me(), new ﬁx().me(), new ゛x().me(), new x‍y().me(), new คำ().me(), new 𞓐().me()]; } }
show(() => new Q().all());
show(() => new $().twin());
show(() => new $Reg().twin());
show(() => new None().twin());
show(() => new match().twin());
show(() => new type().twin());
show(() => new len().twin());
show(() => new TimeoutError().twin());
show(() => new self().twin());
show(() => new JsObject().twin());
show(() => new ClassVar().twin());
show(() => new _Node().twin());
show(() => new __x().twin());
show(() => new __all__().twin());
show(() => new \u0041bc().twin());
show(() => new ﬁx().twin());
show(() => new ゛x().twin());
show(() => new x‍y().twin());
show(() => new คำ().twin());
show(() => new 𞓐().twin());
class $Err extends Error { constructor(m: string) { super(m); this.name = '$Err'; } }
show(() => { throw new $Err('boom'); });
show(() => [new $Err('q') instanceof Error, new $Err('q').constructor.name, String(new $Err('z'))]);
class $A { static #c = 1; #p = 2; get p() { return this.#p; } set p(v) { this.#p = v; } static bump() { return ++$A.#c; } }
show(() => { const o = new $A(); o.p = 9; return [o.p, $A.bump(), $A.bump()]; });
class $Text { a() { return 1; } }
show(() => String($Text));
show(() => `${$Text}`);
