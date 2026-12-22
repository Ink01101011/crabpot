import * as checks from "./m01_checks.ts"
import { parse } from "./m01_checks.ts"
function f(): string {
  const checks: number[] = [1, 2]
  const parse = (s: string) => "loc:" + s
  return String(checks.length) + parse("a")
}
export function probe(): string { return f() + "|" + checks.name() + "|" + parse("b") }
