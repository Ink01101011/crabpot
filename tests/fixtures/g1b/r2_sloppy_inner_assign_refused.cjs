var h = function named() {
  named = 1;
  return typeof named + ':' + arguments.length + ':' + (typeof h === 'function');
};
exports.probe = function () { return h(1, 2); };
