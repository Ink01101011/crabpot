// A single non-NFKC name whose spelling is visible: function and class .name.
function ﬁnd(): number { return 1; }
class Ｗidget {}
export function probe(): string {
  const 𝐟 = () => 2;
  return JSON.stringify([ﬁnd.name, Ｗidget.name, 𝐟.name, new Ｗidget().constructor.name]);
}
