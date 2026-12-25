exports.probe = function () {
  var o = {}; o[Symbol("it's")] = 1;
  console.log(o);
  return 'done';
};
