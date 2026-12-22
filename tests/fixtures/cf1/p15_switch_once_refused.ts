// J105-CF1: the switch forms `tests/b3_switch_block.rs` pinned as refused before job CF: a block
// clause that falls through, a `default` before a case, a `break` inside the last clause's block.
function fall(n: number): string {
  const o: string[] = [];
  switch (n) {
    case 1: {
      o.push("a");
    }
    case 2:
      o.push("b");
      break;
  }
  return o.join("");
}

function deflt(n: number): string {
  let r = "";
  switch (n) {
    default:
      r = "d";
      break;
    case 1:
      r = "one";
      break;
  }
  return r;
}

function midbreak(n: number): number {
  let r = 0;
  switch (n) {
    case 1: {
      if (r === 0) break;
      r = 2;
    }
  }
  return r;
}

export function probe(): string {
  return JSON.stringify([fall(1), fall(2), fall(3), deflt(1), deflt(2), midbreak(1), midbreak(2)]);
}
