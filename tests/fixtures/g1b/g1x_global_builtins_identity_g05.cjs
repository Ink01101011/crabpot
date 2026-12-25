var freeGlobal = typeof global == 'object' && global && global.Object === Object && global;
var root = freeGlobal || Function('return this')();
exports.probe = function () {
  return [global.Object === Object, root.Symbol === Symbol, root.Map === Map, root.Set === Set, root.Date === Date,
    root.DataView === DataView, root.Uint8Array === Uint8Array, root.Buffer === Buffer, String(root['__core-js_shared__']),
    !!freeGlobal, Object.create === root.Object.create, root.Object.getOwnPropertySymbols === Object.getOwnPropertySymbols,
    root.Object.create.length, root.Object.defineProperty.length, typeof root.Object.defineProperty, root.Date.now() > 0].join();
};
