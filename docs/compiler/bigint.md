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
| `BigInt(x)` | `_js_bigint` (row `global.BigInt`) | V8's RangeError / SyntaxError / TypeError texts; strings of any length (StringToBigInt read in chunks past Python's 4,300-digit `int()` limit; at the start SHA a 5,000-digit string raised Python's `ValueError`) |
| `BigInt.asIntN(bits, x)`, `BigInt.asUintN(bits, x)` | `_js_bigint_as_int_n` / `_js_bigint_as_uint_n` | ToIndex of `bits` (V8's RangeError `Invalid value: not (convertible to) a safe integer`), ToBigInt of `x` |
| `+ - * / % **`, unary `-`, `~ & \| ^ << >>`, `++ --`, every compound assignment | the operator helpers' BigInt branches; `**` of a proven BigInt is `_js_pow` | truncating `/`, `%` with the dividend's sign, `Division by zero`, `Exponent must be positive`, `Maximum BigInt size exceeded`, `>>>` is `BigInts have no unsigned right shift, use >> instead`, unary `+` `Cannot convert a BigInt value to a number`, a BigInt with any other type `Cannot mix BigInt and other types, use explicit conversions` |
| `< <= > >=`, `== !=` with a Number, a string, a boolean | `_js_bigint_less`, `_js_loose_eq` | exact against a double; a string is read as StringToBigInt, `undefined` (every comparison false) when it is none |
| `=== !==`, `Object.is`, `Map` / `Set` keys, `includes` / `indexOf` | `_JsBigInt.__eq__` / `__hash__` | `1n !== 1`, `1n === BigInt(1)` |
| `String(n)`, template, `+ ''`, `n.toString(radix)` | `_js_str`, `_js_int_to_radix` | any length (Python's 4,300-digit `str()` limit is not JS's) |
| `Number(n)` | `_js_number` | nearest double, ties to even, `±Infinity` past the range |
| truthiness, `typeof` | `_js_truthy`, `_js_typeof` | `0n` is falsy; `'bigint'` |
| `JSON.stringify` | `_js_json` | `Do not know how to serialize a BigInt` |
| `Math.*`, `isNaN`, `isFinite`, `+n` | ToNumber | `Cannot convert a BigInt value to a number` |
| `BigInt` read as a value | `_JS_BIGINT_FN` (row `global.BigInt.value`) | `typeof` `'function'`, identity, a call is `BigInt(x)`, `name` / `length`, `asIntN` / `asUintN`, `String(BigInt)`, `BigInt.prototype` with `valueOf` / `toString` / `toLocaleString` / `constructor` read as values (called alone: V8's `requires that 'this' be a BigInt`) |
| `n.valueOf()`, `n.toString(radix)`, `n.toLocaleString()` | `_js_m_valueOf`, `_js_m_toString`, `_js_call_member` | the BigInt itself; digits in the radix; with no locale or `'en-US'`, the digits grouped by threes (`-1,234,567`) |
| `DataView` `getBigInt64` / `getBigUint64` / `setBigInt64` / `setBigUint64` | `_binary` | ToBigInt of the value (a number is V8's TypeError), modulo 2**64 |
| `~x`, `x & y`, `x \| y`, `x ^ y`, `x << y`, `x >> y`, `x >>> y` on unproven operands | `_js_bnot`, `_js_band`, ... | a number, string, boolean, `null` or `undefined` keeps the number path; anything else takes ToNumeric once, left first (`_js_bitwise_slow`), so an object whose `valueOf` answers a BigInt is one |

## 3. Not exact yet, by name

- `n.toLocaleString(locale, options)` with a locale other than `'en-US'` or any options: ICU's
  formatting (`de-DE` is `1.234`); a run-time refusal
  (`crabpot: BigInt.prototype.toLocaleString with a locale or options (ICU formatting) is outside
  the subset`). With no locale it is the en-US grouping, as the Date rows read Node's default
  locale.
- `BigInt64Array` / `BigUint64Array`: the element type belongs to the typed-array model of job BY
  (`_binary.py`); the conversion it needs is in core (`_JsBigInt._js_of`, ToBigInt), and the
  DataView's BigInt64 / BigUint64 accessors already use it. Until BY takes it,
  `new BigInt64Array(...)` stays refused as `new BigInt64Array`.
- `BigInt.prototype.valueOf.call(x)` (object-inspect's `bigIntValueOf.call(obj)`): the value reads
  and is called with `this` once the function model's `.call` (job FM, FM3) is in; the methods
  already take `this` as the keyword `_js_this`, FM3's convention.
- `Object(1n)` (a boxed BigInt), `x instanceof BigInt`, `new BigInt(x)` (V8's `BigInt is not a
  constructor`): the builtins-as-values / prototype model (jobs FM4, RF, PM).
- `a ** b` where neither operand is proven a BigInt: the number `**` (J87-3) is refused, so an
  unproven BigInt `**` is too.
