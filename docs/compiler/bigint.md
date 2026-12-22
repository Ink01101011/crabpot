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
  BigInt branches sit after them. MEASURED (J105-BI1-scripts/perf/wrapper-start.txt, best of 7):
  `int + int` 12-18 ns; `_JsBigInt(a.value + b.value)` (what the compiler writes for two proven
  BigInts) 59-71 ns; `_js_add` of two BigInts 109-135 ns. The facts (`types::Fact::big` /
  `bigint`) let the compiler write the inline form for proven BigInts; unproven values go through
  the helpers, which answer exactly or raise Node's TypeError.

## 2. What is exact

| Area | Lowering | Notes |
|---|---|---|
| literals `5n`, `0xffn`, `0o17n`, `0b101n`, `1_000n` | `_JsBigInt(<decimal>)` | |
| `BigInt(x)` | `_js_bigint` (row `global.BigInt`) | V8's RangeError / SyntaxError / TypeError texts; strings of any length (StringToBigInt past Python's 4,300-digit `int()` limit by divide and conquer, J105-BIX; at the start SHA a 5,000-digit string raised Python's `ValueError`) |
| `BigInt.asIntN(bits, x)`, `BigInt.asUintN(bits, x)` | `_js_bigint_as_int_n` / `_js_bigint_as_uint_n` | ToIndex of `bits` (V8's RangeError `Invalid value: not (convertible to) a safe integer`), ToBigInt of `x` |
| `+ - * / % **`, unary `-`, `~ & \| ^ << >>`, `++ --`, every compound assignment | the operator helpers' BigInt branches; `**` and `**=` are `_js_pow` (section 4) | truncating `/`, `%` with the dividend's sign, `Division by zero`, `Exponent must be positive`, `Maximum BigInt size exceeded` (J105-BIX: up front when `b * log2|a|` is past 2**30 + 2 bits, so `3n ** 678000000n` raises at once where Node takes 10 s), `>>>` is `BigInts have no unsigned right shift, use >> instead`, unary `+` `Cannot convert a BigInt value to a number`, a BigInt with any other type `Cannot mix BigInt and other types, use explicit conversions` |
| `< <= > >=`, `== !=` with a Number, a string, a boolean, an object | `_js_bigint_less`, `_js_loose_eq` | exact against a double; a string is read as StringToBigInt, `undefined` (every comparison false) when it is none. V8's deviation, reproduced (J105-BIX, B1): in `x < y`, `x <= y`, `x > y`, `x >= y` where the source's RIGHT operand `y` is an object whose primitive is a string and `x`'s primitive is a BigInt, V8 v26.13.0 reads that string with ToNumber, not StringToBigInt (NaN: false). Recorded Node answers: `1n < ["1.5"]` true but `1n < "1.5"` false; `1n > o("0.5")` true; `1n <= ["1.5"]` true; `10n**30n < o("1e30")` true; `15n < o("0x10")` true; `1n < o("x")` false; and the spec where the object is on the left (`o("1.5") < 2n` false, `["1.5"] > 1n` false) and for `==` (`1n == ["1.0"]` false); `o(s)` is `{ valueOf() { return s } }` (fixture `tests/fixtures/bi1/t07_object_compare.ts`) |
| `=== !==`, `Object.is`, `Map` / `Set` keys, `includes` / `indexOf` | `_JsBigInt.__eq__` / `__hash__` | `1n !== 1`, `1n === BigInt(1)` |
| `String(n)`, template, `+ ''`, `n.toString(radix)` | `_js_str`, `_js_int_to_radix` | any length (Python's 4,300-digit `str()` limit is not JS's). J105-BIX (M3), near Node's time: radix 2 / 8 / 16 are `format`, 4 and 32 regroup its bits, 10 past the limit is CPython 3.12 `_pylong`'s exact `decimal` split, any other radix divide and conquer (`String(10n ** 1000000n)` 0.4-0.8 s where Node takes 0.24 s and BI1 took 6 s; `(2n ** 1000000n).toString(16)` instant, BI1 22 s) |
| `Number(n)` | `_js_number` | nearest double, ties to even, `±Infinity` past the range |
| truthiness, `typeof` | `_js_truthy`, `_js_typeof` | `0n` is falsy; `'bigint'` |
| `JSON.stringify` | `_js_json` | `Do not know how to serialize a BigInt` |
| `Math.*`, `isNaN`, `isFinite`, `+n` | ToNumber | `Cannot convert a BigInt value to a number` |
| `BigInt` read as a value | `_JS_BIGINT_FN` (row `global.BigInt.value`) | `typeof` `'function'`, identity, a call is `BigInt(x)`, `name` / `length`, `asIntN` / `asUintN`, `String(BigInt)`, `BigInt.prototype` with `valueOf` / `toString` / `toLocaleString` / `constructor` read as values (called alone: V8's `requires that 'this' be a BigInt`) |
| `n.valueOf()`, `n.toString(radix)`, `n.toLocaleString()` | `_js_m_valueOf`, `_js_m_toString`, `_js_call_member` | the BigInt itself; digits in the radix; with no locale or `'en-US'`, the digits grouped by threes (`-1,234,567`) |
| `DataView` `getBigInt64` / `getBigUint64` / `setBigInt64` / `setBigUint64` | `_binary` | ToBigInt of the value (a number is V8's TypeError), modulo 2**64 |
| `arr[1n]`, `s[1n]`, `arr[1n] = v`, `1n in arr` | `_js_index_key` | J105-BIX (M1): ToPropertyKey of a BigInt is its decimal text, so a non-negative BigInt is an array or string index (`arr[-0n]` is `arr[0]`); a negative one names no element |
| `arr.sort((a, b) => ...)` | `_js_m_sort` | J105-BIX (M2): the comparator's answer through ToNumber (SortCompare), so a BigInt answer is V8's `Cannot convert a BigInt value to a number` and a numeric string orders |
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
- `x.toFixed(d)` (and the other Number-only methods) on a BigInt: Node's TypeError is worded by
  the source text (`(intermediate value).toFixed is not a function`, `a.toFixed is not a
  function`), which the runtime does not have; a run-time refusal (J105-BIX, m1:
  `crabpot: .toFixed() on _JsBigInt is outside the subset`) rather than another text.
- `n ** m` of two BigInts whose answer is within two bits of V8's 2**30-bit maximum is computed
  before V8's RangeError is known (a borderline width, no wrong answer, but CPython's multiplication of a billion-bit int is slow; not measured).

## 4. `**` (owner ruling 2026-12-22, lifts J87-3)

`a ** b` and `a **= b` on any operands are `_js_pow`: ToNumeric of each; two BigInts exactly (as
above); a BigInt and anything else the mixing TypeError; two numbers V8's `math::pow`
(`src/numbers/ieee754.cc` of V8 14.6.202.34, Node v26.13.0's), whose default
`--use-std-math-pow` answers NaN for a NaN exponent and for `±1 ** ±Infinity`, `x * x` for `x ** 2`,
`sqrt(x + 0)` for `x ** 0.5` (`Infinity` for `-Infinity`), and C's `pow` otherwise. Python's
`math.pow` is that same C `pow` of the host libm, so `_js_pow` takes V8's two shortcuts and the
JS special values and leaves the rest to `math.pow`. Two integer literals with an exact answer up to
2**53 still fold to the number.

Proof (J105-BIX-scripts/pow): 1,816,907 double pairs, enumerated (±0, ±Infinity, NaN, ±1, ±0.5,
±2, the subnormal and normal edges, the largest double, `1 ± 2**-52`, 2**53, every integer
exponent in -1100..1100, halves, 1/3, ±1e308) and fuzzed (random bit patterns, bases near 1 with
exponents to ±80,000, log-uniform bases with finite answers, integer and negative bases, subnormal
bases, 40,000 random bases for each of the exponents 2, 0.5, -2, -0.5, 3, 1.5, -1, 4), Node's
`x ** y` (equal to `Math.pow` on every pair) against `_js_pow` by float64 bits: **0 differences** on
Python 3.11.15, 3.12.13 and 3.15.2. Before the two shortcuts `_js_pow` differed on 83 pairs
(`1.7976931348623157e308 ** 0.5`: Node `1.3407807929942596e154`, C pow `...597e154`;
`(-19.149364316521712) ** 2`: Node `366.69815372687503`, C pow `366.6981537268751`). The proof
holds for one host: Node and CPython reach the same libm `pow` (macOS libm here, glibc on Linux).
