// J105-CF1: a `break` inside an `if`, a block or a `try` of a case leaves the switch; a `continue`
// inside a case continues the enclosing loop; a `return` inside a case returns.
function kinds(events: Array<{ type: string; id: number }>): string {
  const log: string[] = [];
  for (const ev of events) {
    switch (ev.type) {
      case "skip":
        continue;
      case "add": {
        if (ev.id < 0) break;
        log.push("add" + ev.id);
        break;
      }
      case "try":
        try {
          if (ev.id === 0) break;
          log.push("try" + ev.id);
        } finally {
          log.push("fin" + ev.id);
        }
        log.push("after-try" + ev.id);
      case "fall":
        if (ev.id > 5) {
          log.push("big");
          break;
        }
        log.push("fell" + ev.id);
        break;
      default:
        if (ev.id === 99) continue;
        log.push("default" + ev.id);
    }
    log.push("|");
  }
  return log.join(" ");
}

function find(xs: number[], want: number): string {
  for (const x of xs) {
    switch (x % 3) {
      case 0:
        if (x === want) return "found " + x;
        break;
      case 1:
        if (x > want) {
          return "past " + x;
        }
      default:
        continue;
    }
  }
  return "none";
}

export function probe(): string {
  return JSON.stringify([
    kinds([
      { type: "add", id: 1 },
      { type: "add", id: -1 },
      { type: "skip", id: 0 },
      { type: "try", id: 0 },
      { type: "try", id: 2 },
      { type: "try", id: 7 },
      { type: "fall", id: 3 },
      { type: "zzz", id: 99 },
      { type: "zzz", id: 4 },
    ]),
    find([1, 2, 3, 6], 6),
    find([1, 2, 4, 9], 3),
    find([2, 5], 9),
  ]);
}
