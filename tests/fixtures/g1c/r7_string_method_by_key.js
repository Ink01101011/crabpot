// J105-G1C (lodash `createCaseFirst`): a string method called by a key held in a variable.
function caseFirst(methodName) {
  return function (s) { var chr = s.charAt(0); return chr[methodName]() + s.slice(1); };
}
export function probe() {
  var names = ['toUpperCase', 'toLowerCase', 'trim', 'trimStart', 'trimEnd'];
  return JSON.stringify([caseFirst('toUpperCase')('abc'), caseFirst('toLowerCase')('XYZ'),
    names.map(function (m) { var s = ' Ab '; return s[m](1, 2); })]);
}
