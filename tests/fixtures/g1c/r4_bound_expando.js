// J105-G1C row 4: events' `_onceWrap`: an own property written on a bound function, read back, and seen by
// `in` and `Object.keys`.
function onceWrapper() { this.fired = true; return this.listener; }
function wrap(listener) {
  var state = { fired: false, listener: listener };
  var wrapped = onceWrapper.bind(state);
  wrapped.listener = listener;
  state.wrapFn = wrapped;
  return wrapped;
}
export function probe() {
  function l() { return 1; }
  var w = wrap(l);
  return JSON.stringify([w.listener === l, typeof w.other, 'listener' in w, Object.keys(w),
    w() === l, w.name, w.length]);
}
