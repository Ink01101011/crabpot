'use strict';
function pm() {
  return 0;
}
pm.test = (input, regex, { glob }) => `${input} ${glob}`;
module.exports = pm;
