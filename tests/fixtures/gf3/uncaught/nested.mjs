function f() {
  try {
    throw 'in';
  } catch (e) {
    throw { e };
  }
}
f();
