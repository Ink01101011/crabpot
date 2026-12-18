function check(kind: string, xs: number[]): string[] {
  const out: string[] = [];
  switch (kind) {
    case "plain":
      out.push("plain");
      break;
    case "block": {
      const big = xs.filter((x) => x > 1);
      if (big.length) out.push(`big ${big.length}`);
      break;
    }
    case "ret": {
      if (xs.length === 0) return ["empty"];
      return [`n${xs.length}`];
    }
    default: {
      out.push("other");
    }
  }
  return out;
}

export function probe(): string {
  return JSON.stringify([check("plain", []), check("block", [1, 2, 3]), check("block", []), check("ret", []), check("ret", [1]), check("x", [])]);
}
