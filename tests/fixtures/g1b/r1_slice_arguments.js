function collect() { return [].slice.call(arguments); }
function viaProto() { return Array.prototype.slice.call(arguments); }
export function probe() { return JSON.stringify([collect(), collect(1, 'a'), viaProto(2, 3), Array.isArray(collect(1))]); }
