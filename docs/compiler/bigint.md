# The BigInt value model (1.0.0)

Status: owner ruling 2026-12-22 ("BigInt = add a unit in 1.0.0"), unit J105-BI1. Every JavaScript
answer named here is the recorded output of Node v26.13.0 for a probe of the unit (bantamkit
`.shiftwork/briefs-job105/J105-BI1-scripts/probes/`); none is written from memory.

## 1. Representation: a loanword, not a Python `int`

A JS BigInt is `_JsBigInt` (core `runtime.py`, J86): one slot, `value`, a Python `int`. It is not
an `int` and not a subclass of one.

- **Why not a plain `int`.** The number model already spells an exact Number as a Python `int`
  (J86 / FX4 "int when exact": `1` and `1.0` are both the Number 1). A BigInt as an `int` would make
  `1n` and `1` the same value: `typeof`, `===`, `Object.is`, `Map` / `Set` keys, `JSON.stringify`
  (a TypeError for a BigInt) and every mixing TypeError would be wrong without a run-time mark.
- **Why not an `int` subclass.** Every number fast path tests `type(x) is int`, but many helpers and
  every `isinstance(x, int)` check would accept a subclass as a Number; each would need a guard, and
  Python's own `int` operators on a subclass answer a plain `int` (the BigInt-ness is lost silently).
- **The wrapper costs only where BigInts are used.** A Number never meets `_JsBigInt` code: the
  number fast paths (`type(x) is int`, `type(x) is float`) come first in every helper, and the
  BigInt branches sit after them. MEASURED (J105-BI1-scripts/perf/wrapper.txt, best of 7):
  `int + int` 12-18 ns; `_JsBigInt(a.value + b.value)` (what the compiler writes for two proven
  BigInts) 59-71 ns; `_js_add` of two BigInts 109-135 ns. The facts (`types::Fact::big` /
  `bigint`) let the compiler write the inline form for proven BigInts; unproven values go through
  the helpers, which answer exactly or raise Node's TypeError.

## 2. What is exact

| Area | Lowering | Notes |
|---|---|---|
| literals `5n`, `0xffn`, `0o17n`, `0b101n`, `1_000n` | `_JsBigInt(<decimal>)` | |
| `BigInt(x)` | `_js_bigint` (row `global.BigInt`) | V8's RangeError / SyntaxError / TypeError texts; strings of any length (StringToBigInt read in chunks past Python's 4,300-digit `int()` limit) |
| `BigInt.asIntN(bits, x)`, `BigInt.asUintN(bits, x)` | `_js_bigint_as_int_n` / `_js_bigint_as_uint_n` | ToIndex of `bits` (V8's RangeError `Invalid value: not (convertible to) a safe integer`), ToBigInt of `x` |
| `+ - * / % **`, unary `-`, `~ & \| ^ << >>`, `++ --`, every compound assignment | the operator helpers' BigInt branches; `**` of a proven BigInt is `_js_pow` | truncating `/`, `%` with the dividend's sign, `Division by zero`, `Exponent must be positive`, `Maximum BigInt size exceeded`, `>>>` is `BigInts have no unsigned right shift, use >> instead`, unary `+` `Cannot convert a BigInt value to a number`, a BigInt with any other type `Cannot mix BigInt and other types, use explicit conversions` |
| `< <= > >=`, `== !=` with a Number, a string, a boolean | `_js_bigint_less`, `_js_loose_eq` | exact against a double; a string is read as StringToBigInt, `undefined` (every comparison false) when it is none |
| `=== !==`, `Object.is`, `Map` / `Set` keys, `includes` / `indexOf` | `_JsBigInt.__eq__` / `__hash__` | `1n !== 1`, `1n === BigInt(1)` |
| `String(n)`, template, `+ ''`, `n.toString(radix)` | `_js_str`, `_js_int_to_radix` | any length (Python's 4,300-digit `str()` limit is not JS's) |
| `Number(n)` | `_js_number` | nearest double, ties to even, `±Infinity` past the range |
| truthiness, `typeof` | `_js_truthy`, `_js_typeof` | `0n` is falsy; `'bigint'` |
| `JSON.stringify` | `_js_json` | `Do not know how to serialize a BigInt` |
| `Math.*`, `isNaN`, `isFinite`, `+n` | ToNumber | `Cannot convert a BigInt value to a number` |
| `BigInt` read as a value | `_JS_BIGINT_FN` (row `global.BigInt.value`) | `typeof` `'function'`, identity, a call is `BigInt(x)`, `new` is `BigInt is not a constructor`, `name` / `length`, `asIntN` / `asUintN`, `BigInt.prototype` with `valueOf` / `toString` (also through `.call`) |
| `n.valueOf()` | `_js_m_valueOf` | the BigInt itself |
| `DataView` `getBigInt64` / `getBigUint64` / `setBigInt64` / `setBigUint64` | `_binary` | ToBigInt of the value, modulo 2**64 |

## 3. Refused, by name

- `n.toLocaleString()`: Node formats through ICU with the process locale (`1,234,567` under
  `en-US`); an exact answer needs ICU's data and the host's locale, so it is refused
  (`crabpot: BigInt.prototype.toLocaleString (ICU locale formatting) is outside the subset`).
- `BigInt64Array` / `BigUint64Array`: the element type belongs to the typed-array model of job BY
  (`_binary.py`); the conversions it needs (`_js_to_bigint`, `_js_bigint_as_int_n`) are in core.
  Until BY takes them, `new BigInt64Array(...)` stays refused as `new BigInt64Array`.
- `Object(1n)` (a boxed BigInt) and `x instanceof BigInt`: the builtins-as-values / prototype model
  (jobs FM4, RF, PM).
