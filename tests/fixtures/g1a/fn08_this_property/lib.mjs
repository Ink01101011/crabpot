export function tool() {
  return 'tool';
}
tool.base = 100;
tool.get = function (a, b) {
  return this.base + a + (b === undefined ? 0 : b);
};
