const S = {};
function chain(has) { const ctx = { has }; ctx.red = S.red.bind(ctx); ctx.bold = S.bold.bind(ctx); return ctx; }
function init(code) {
  return function (txt) {
    if (this !== void 0 && this.has !== void 0) {
      this.has.push(code);
      return txt === void 0 ? this : '<' + this.has.join(';') + '>' + txt;
    }
    return txt === void 0 ? chain([code]) : '<' + code + '>' + txt;
  };
}
S.red = init(31);
S.bold = init(1);
export function probe() {
  const bound = S.bold.bind({ has: [9] });
  return [S.red('x'), S.red().bold('y'), S.red().bold().red('w'), bound('z')].join('|');
}
