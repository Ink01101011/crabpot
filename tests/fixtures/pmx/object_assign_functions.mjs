function lib(x) { return "lib:" + x; }
lib.test = function (s) { return s.length; };
lib.VERSION = "1.0";
Object.defineProperty(lib, "hidden", { value: 1, enumerable: false });
Object.defineProperty(lib, "g", { get() { return this.VERSION + "!"; }, enumerable: true });
function api(x) { return lib(x); }
Object.assign(api, lib);
const o = Object.assign({}, lib, { z: 1 });
export function probe() {
  return [api("a"), api.test("abc"), api.VERSION, api.g, "hidden" in api, Object.keys(api).join(), Object.keys(o).join(), o.g, api.name, typeof Object.assign(lib, { more: 2 }).more].join("|");
}
