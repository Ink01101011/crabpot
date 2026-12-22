const err = "module-err"
function f(): string {
  try { throw new Error("x") } catch (err: any) { return err.message + "|" + typeof err }
}
export function probe(): string { return f() + "|" + err }
