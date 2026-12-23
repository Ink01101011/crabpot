const o: any = {};
o.emit = function emit(type: string) {
  const args: unknown[] = [];
  for (let i = 1; i < arguments.length; i++) args.push(arguments[i]);
  return typeof type === 'function' ? 'fn' : type + ':' + args.join(',') + ':' + arguments.length;
};
export function probe(): string {
  return [o.emit('a'), o.emit('b', 1, 2), o.emit()].join(' | ');
}
