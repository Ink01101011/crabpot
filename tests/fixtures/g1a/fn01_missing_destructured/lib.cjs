'use strict';
function pm(glob) {
  return 'pm:' + glob;
}
pm.test = (input, regex, options, { glob, posix } = {}) => {
  return [input, String(regex), options, glob, posix].join('|');
};
module.exports = pm;
