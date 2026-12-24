type Tok = { kind: string; text: string; pos: number };
class Lexer {
  #src: string;
  #re = /\s*(?:(\d+(?:\.\d+)?)|([A-Za-z_]\w*)|(\*\*|[-+*/%()=;]))/y;
  constructor(src: string) { this.#src = src; }
  *tokens(): Generator<Tok> {
    this.#re.lastIndex = 0;
    let m: RegExpExecArray | null;
    while ((m = this.#re.exec(this.#src)) !== null) {
      const [whole, num, id, op] = m;
      const kind = num !== undefined ? 'num' : id ? 'id' : 'op';
      yield { kind, text: num ?? id ?? op, pos: m.index + whole.length };
    }
  }
  get length() { return this.#src.length; }
}
class ParseError extends Error {
  constructor(message: string, public_pos?: number) { super(message); this.name = 'ParseError'; }
}
class Parser {
  toks: Tok[];
  i = 0;
  vars = new Map<string, number>();
  constructor(lex: Lexer) { this.toks = [...lex.tokens()]; }
  get peek(): Tok | undefined { return this.toks[this.i]; }
  take(text?: string): Tok {
    const t = this.toks[this.i++];
    if (!t || (text && t.text !== text)) throw new ParseError(`expected ${text ?? 'token'} got ${t?.text ?? 'eof'}`);
    return t;
  }
  program(): number[] {
    const out: number[] = [];
    while (this.peek) {
      out.push(this.statement());
      if (this.peek?.text === ';') this.take();
    }
    return out;
  }
  statement(): number {
    if (this.peek?.kind === 'id' && this.toks[this.i + 1]?.text === '=') {
      const name = this.take().text;
      this.take('=');
      const v = this.expr();
      this.vars.set(name, v);
      return v;
    }
    return this.expr();
  }
  expr(): number {
    let v = this.term();
    while (this.peek && '+-'.includes(this.peek.text)) v = this.take().text === '+' ? v + this.term() : v - this.term();
    return v;
  }
  term(): number {
    let v = this.factor();
    while (this.peek && ['*', '/', '%'].includes(this.peek.text)) {
      const op = this.take().text;
      const r = this.factor();
      v = op === '*' ? v * r : op === '/' ? v / r : v % r;
    }
    return v;
  }
  factor(): number {
    const b = this.unary();
    if (this.peek?.text === '**') { this.take(); return b ** this.factor(); }
    return b;
  }
  unary(): number {
    const t = this.take();
    if (t.text === '-') return -this.unary();
    if (t.text === '(') { const v = this.expr(); this.take(')'); return v; }
    if (t.kind === 'num') return parseFloat(t.text);
    if (t.kind === 'id') {
      if (!this.vars.has(t.text)) throw new ParseError('unbound ' + t.text);
      return this.vars.get(t.text)!;
    }
    throw new ParseError(`bad token '${t.text}' at ${t.pos}`);
  }
}
export function probe() {
  const out: unknown[] = [];
  const shared = new Parser(new Lexer('a = 3; b = a ** 2 ** 1; b % 4; -(a - b) / 0; 0 * -1'));
  const alias = shared.vars;
  out.push(shared.program().map(String), [...alias], [...alias.keys()].join('|'));
  for (const src of ['1 +', 'x * 2', '(1', '2 ** -1', '7 / 2 % 2', ')', '1.5*4;;']) {
    try { out.push(new Parser(new Lexer(src)).program()); }
    catch (e) { out.push(e instanceof ParseError ? `${e.name}: ${e.message}` : 'other ' + String(e)); }
  }
  out.push(new Lexer('abc').length + 1, String(new ParseError('z')));
  return JSON.stringify(out);
}
