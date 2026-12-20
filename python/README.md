# crabpot-runtime

The runtime support module that Python code compiled by [crabpot](https://github.com/Ink01101011/crabpot)
imports when it is compiled with `--runtime-module crabpot_runtime`. Pure standard library.

The version of this package is the version of the crabpot that generated the code. A generated module checks the
installed `crabpot_runtime` (version and `RUNTIME_SHA256`) when it is imported and stops loudly on a mismatch.
