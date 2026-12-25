'use strict';
function pm() {
  return 0;
}
pm.test = function (input, regex, options) {
  return `${this === pm} ${input} ${regex} ${options}`;
};
module.exports = pm;
