# Third-party notices

The standalone compiler was extracted from the MIT-licensed source recorded in [migration and provenance](docs/release/compiler-import.md). Copyright (c) 2026 Ink01101011 is preserved in [LICENSE](LICENSE) and the [original MIT notice](LICENSES/upstream-MIT.txt).

The root Cargo.lock pins direct and transitive Rust dependencies. A complete dependency license inventory, generated-runtime notice audit and distribution artifact verification are still required before publication. This is not a completed compliance inventory.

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
