// `#x` of null / undefined, read, written and tested with `in`.
class N {
  #x = 1
  static r(o: any): string { try { return String(o.#x) } catch (e) { return (e as Error).message } }
  static w(o: any): string { try { o.#x = 2; return 'ok' } catch (e) { return (e as Error).message } }
  static i(o: any): string { try { return String(#x in o) } catch (e) { return (e as Error).message } }
}
export function probe(): string {
  return JSON.stringify([N.r(null), N.r(undefined), N.w(null), N.w(undefined), N.i(null), N.i(undefined), N.i(3)])
}
