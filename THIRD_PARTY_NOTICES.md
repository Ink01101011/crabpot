# Third-party notices

The standalone compiler was extracted from the MIT-licensed source recorded in [migration and provenance](docs/release/compiler-import.md). Copyright (c) 2026 Ink01101011 is preserved in [LICENSE](LICENSE) and the [original MIT notice](LICENSES/upstream-MIT.txt).

The root Cargo.lock pins direct and transitive Rust dependencies. The linked crates are listed in [dependency licences](docs/release/dependency-licences.md). This is an inventory, not legal advice; distribution artifact verification is still required before publication.

## Adapted code in the generated runtime

`python/crabpot/_math.py` (written by `--emit-runtime`, and part of a module compiled with the runtime inlined) is adapted
from V8's `src/base/ieee754.cc`, itself adapted from fdlibm. The file carries both notices, in every form it is shipped in.

`Array.prototype.sort` in `python/crabpot/runtime.py` (`_JS_V8_MIN_GALLOP` and what follows) is adapted from V8's
`third_party/v8/builtins/array-sort.tq`, under the same V8 licence; `_math.py` always ships with it.

fdlibm:

> Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved. Developed at SunSoft, a Sun Microsystems, Inc.
> business. Permission to use, copy, modify, and distribute this software is freely granted, provided that this notice
> is preserved.

V8 (BSD 3-Clause):

> Copyright 2016 the V8 project authors. All rights reserved. Redistribution and use in source and binary forms, with
> or without modification, are permitted provided that the following conditions are met:
>
> - Redistributions of source code must retain the above copyright notice, this list of conditions and the following
> disclaimer.
>
> - Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the
> following disclaimer in the documentation and/or other materials provided with the distribution.
>
> - Neither the name of Google Inc. nor the names of its contributors may be used to endorse or promote products
> derived from this software without specific prior written permission.
>
> THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
> INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
> DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
> SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
> SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
> WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
> OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

`python/crabpot/_math.py` also covers, under the same V8 licence, `x.toString(radix)` (`_js_double_to_radix` in
`runtime.py`, from V8's `src/numbers/conversions.cc`) and the special cases of `**` (`_numeric.py`, from
`src/numbers/ieee754.cc`).

`python/crabpot/_inspect.py` is ported from Node's `lib/internal/util/inspect.js` (v26.13.0, MIT), and the base64
decoder of `python/crabpot/_binary.py` from simdutf 7.7.0 (MIT). Each file carries its notice in every form it is
shipped in (`tests/shipped.rs`).

Node.js (MIT):

> Copyright Node.js contributors. All rights reserved.
>
> Copyright Joyent, Inc. and other Node contributors. All rights reserved.
>
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to
> deal in the Software without restriction, including without limitation the
> rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
> sell copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in
> all copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
> FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
> IN THE SOFTWARE.

simdutf (MIT):

> Copyright 2021 The simdutf authors
>
> Permission is hereby granted, free of charge, to any person obtaining a copy of
> this software and associated documentation files (the "Software"), to deal in
> the Software without restriction, including without limitation the rights to
> use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
> the Software, and to permit persons to whom the Software is furnished to do so,
> subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
> FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
> COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
> IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
> CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

`python/crabpot/_url.py` ports parts of Ada (MIT), the URL parser of Node: its domain-to-ASCII, normalization and label
checks. **The file does not carry this notice yet** (open decision: shipped bytes).

Ada (MIT):

> Copyright 2023 Yagiz Nizipli and Daniel Lemire
>
> Permission is hereby granted, free of charge, to any person obtaining a copy of
> this software and associated documentation files (the "Software"), to deal in
> the Software without restriction, including without limitation the rights to
> use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
> the Software, and to permit persons to whom the Software is furnished to do so,
> subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
> FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
> COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
> IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
> CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

## Unicode data in the runtime

`python/crabpot/_unidata.py`, the tables of `python/crabpot/_url.py`, the ASCII collation weights and normalization
tables of `runtime.py` and the locale list of `_node.py` hold data derived from the Unicode Character Database, CLDR and
ICU (recorded from Python's `unicodedata` or from Node v26.13.0).

> UNICODE LICENSE V3
>
> COPYRIGHT AND PERMISSION NOTICE
>
> Copyright © 2016-2025 Unicode, Inc.
>
> NOTICE TO USER: Carefully read the following legal agreement. BY
> DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
> SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
> TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
> DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.
>
> Permission is hereby granted, free of charge, to any person obtaining a
> copy of data files and any associated documentation (the "Data Files") or
> software and any associated documentation (the "Software") to deal in the
> Data Files or Software without restriction, including without limitation
> the rights to use, copy, modify, merge, publish, distribute, and/or sell
> copies of the Data Files or Software, and to permit persons to whom the
> Data Files or Software are furnished to do so, provided that either (a)
> this copyright and permission notice appear with all copies of the Data
> Files or Software, or (b) this copyright and permission notice appear in
> associated Documentation.
>
> THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
> KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
> MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
> THIRD PARTY RIGHTS.
>
> IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
> BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
> OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
> WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
> ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
> FILES OR SOFTWARE.
>
> Except as contained in this notice, the name of a copyright holder shall
> not be used in advertising or otherwise to promote the sale, use or other
> dealings in these Data Files or Software without prior written
> authorization of the copyright holder.
>
> SPDX-License-Identifier: Unicode-3.0

## Test corpus (not distributed)

`tests/corpus/vendor/` holds unmodified sources of third-party npm packages, used only to measure the compiler
(`scripts/corpus/`, `docs/corpus/README.md`). They are excluded from the Cargo package (`Cargo.toml` `exclude`) and
are in no npm or PyPI artifact. Each package keeps its own licence file next to its sources; its `SOURCE.toml` names
the repository and commit (or npm tarball and integrity) and the sha256 of every file.

| Corpus package | Version | Licence | Copyright line (from the package's licence file) |
|---|---|---|---|
| ms | 4.0.0 | MIT | Copyright (c) 2025 Vercel, Inc. |
| semver | 7.8.6 | ISC | Copyright (c) Isaac Z. Schlueter and Contributors |
| uuid | 14.0.3 | MIT | Copyright (c) 2010-2020 Robert Kieffer and other contributors |
| nanoid | 6.0.2 | MIT | Copyright 2017 Andrey Sitnik <andrey@sitnik.es> |
| zod (`v4/core`) | 4.6.7 | MIT | Copyright (c) 2025 Colin McDonnell |
| date-fns (10 functions) | 4.4.0 | MIT | Copyright (c) 2021 Sasha Koss and Lesha Koss |
| lodash-es (10 functions) | 4.18.1 | MIT | Copyright OpenJS Foundation and other contributors <https://openjsf.org/> |
| yaml | 3.0.0-2 | ISC | Copyright Eemeli Aro <eemeli@gmail.com> |
| picomatch | 4.0.7 | MIT | Copyright (c) 2017-present, Jon Schlinkert. |
| kleur | 4.1.5 | MIT | Copyright (c) Luke Edwards <luke.edwards05@gmail.com> (lukeed.com) |
| dequal | 2.0.3 | MIT | Copyright (c) Luke Edwards <luke.edwards05@gmail.com> (lukeed.com) |
| p-limit | 7.3.3 | MIT | Copyright (c) Sindre Sorhus <sindresorhus@gmail.com> (https://sindresorhus.com) |
| yocto-queue | 1.2.2 | MIT | Copyright (c) Sindre Sorhus <sindresorhus@gmail.com> (https://sindresorhus.com) |
| mitt | 3.0.1 | MIT | Copyright (c) 2021 Jason Miller |
| events | 3.3.0 | MIT | Copyright Joyent, Inc. and other Node contributors. |
| qs | 6.17.1 | BSD-3-Clause | Copyright (c) 2014, Nathan LaFreniere and other contributors |
| minimist | 1.2.8 | MIT | Copyright (c) 2013 James Halliday and contributors |

qs's production dependency closure (`tests/corpus/vendor/qs-old-cjs/deps/`, from the npm tarballs):

| Dependency | Version | Licence | Copyright line |
|---|---|---|---|
| call-bind-apply-helpers | 1.0.2 | MIT | Copyright (c) 2024 Jordan Harband |
| call-bound | 1.0.4 | MIT | Copyright (c) 2024 Jordan Harband |
| dunder-proto | 1.0.1 | MIT | Copyright (c) 2024 ECMAScript Shims |
| es-define-property | 1.0.1 | MIT | Copyright (c) 2024 Jordan Harband |
| es-errors | 1.3.0 | MIT | Copyright (c) 2024 Jordan Harband |
| es-object-atoms | 1.1.2 | MIT | Copyright (c) 2024 Jordan Harband |
| function-bind | 1.1.2 | MIT | Copyright (c) 2013 Raynos. |
| get-intrinsic | 1.3.0 | MIT | Copyright (c) 2020 Jordan Harband |
| get-proto | 1.0.1 | MIT | Copyright (c) 2025 Jordan Harband |
| gopd | 1.2.0 | MIT | Copyright (c) 2022 Jordan Harband |
| has-symbols | 1.1.0 | MIT | Copyright (c) 2016 Jordan Harband |
| hasown | 2.0.4 | MIT | Copyright (c) Jordan Harband and contributors |
| math-intrinsics | 1.1.0 | MIT | Copyright (c) 2024 ECMAScript Shims |
| object-inspect | 1.14.0 | MIT | Copyright (c) 2013 James Halliday |
| side-channel-list | 1.0.1 | MIT | Copyright (c) 2024 Jordan Harband |
| side-channel-map | 1.0.1 | MIT | Copyright (c) 2024 Jordan Harband |
| side-channel-weakmap | 1.0.2 | MIT | Copyright (c) 2019 Jordan Harband |
| side-channel | 1.1.1 | MIT | Copyright (c) 2019 Jordan Harband |
