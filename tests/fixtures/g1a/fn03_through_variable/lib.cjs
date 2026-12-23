'use strict';
function pm() {
  return 0;
}
pm.test = (input, regex, options, { glob } = {}) => `${input} ${regex} ${options} ${glob}`;
module.exports = pm;
