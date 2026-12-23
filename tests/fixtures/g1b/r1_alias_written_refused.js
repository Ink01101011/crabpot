var arrayProto = Array.prototype;
arrayProto.extra = 1;
export function probe() { return String([].extra); }
