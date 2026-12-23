export function tool() {
  return 'tool';
}
tool.slice = (...xs) => xs.length + ':' + xs.join(',');
