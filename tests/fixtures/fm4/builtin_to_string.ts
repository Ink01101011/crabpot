export function probe(): string {
  return [String(Map), `${Array.isArray}`, '' + parseInt].join('|');
}
