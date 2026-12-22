// J105-CF1: `break loop` from a switch case inside a labelled loop (a lexer's shape), with a
// fall-through clause and a `continue` that skips the rest of the loop body.
function scan(src: string): string[] {
  const tokens: string[] = [];
  let i = 0;
  let word = "";
  loop: for (; i < src.length; ++i) {
    const ch = src[i];
    switch (ch) {
      case ";":
        break loop;
      case " ":
      case "\t":
        if (word) tokens.push(word);
        word = "";
        continue;
      case "#":
        tokens.push("#");
      case "!":
        word += "!";
        break;
      default:
        word += ch;
    }
    word += "";
  }
  if (word) tokens.push(word);
  tokens.push(String(i));
  return tokens;
}

export function probe(): string {
  return JSON.stringify([scan("ab cd\tef;gh"), scan("x#y !z"), scan("")]);
}
