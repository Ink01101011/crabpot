var arrayProto = Array.prototype;
var splice = arrayProto.splice;
export function probe() { return [splice === arrayProto.splice, splice === Array.prototype.splice, [].splice === splice, typeof splice, splice.name, splice.length, arrayProto.slice.name, arrayProto.slice.length, [].push.length, Array.prototype === Object.getPrototypeOf([])].join(' | '); }
