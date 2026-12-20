"""Python side of the G7b methodology driver (J105-CG3): print what the compiled `corpus_methodologies.main()` answers.

    python3 -I exwf_methodologies.py PARENT        # PARENT holds the package directory `ex_workflow`

The compiled module is `ex_workflow/corpus_methodologies.py`, compiled from exwf_methodologies.ts beside the library
closure. Output: one JSON line per scenario, the same text the TypeScript prints on Node (utf-8, no extra line).
"""
import sys

sys.path.insert(0, sys.argv[1])
from ex_workflow.corpus_methodologies import main  # noqa: E402

sys.stdout.buffer.write(main().encode("utf-8"))
