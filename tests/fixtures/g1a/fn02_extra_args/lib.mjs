export function tool(s) {
  return 'tool ' + s;
}
tool.split = function (a, b) {
  return a + '/' + b;
};
