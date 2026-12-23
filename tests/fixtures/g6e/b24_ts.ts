class E extends Error {
  _m: string | undefined;
  get message(): string { return 'own:' + this._m; }
  set message(v: string) { this._m = v; }
}
class F extends Error { get message(): string { return 'own'; } }
export function probe(): string { return [new E('m').message, String(new E('m')), new E().message, new F().message, new F('m').message].join('|'); }
