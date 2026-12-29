import os
import threading
import types

globals_ = rt._js_node_argv.__globals__
original_program, original_os = globals_["_js_node_program"], globals_["_js_os"]
barrier = threading.Barrier(4)
expected = [sys.executable, os.path.abspath(sys.argv[0]), *sys.argv[1:]]

def abspath(script):
    barrier.wait(10)
    return os.path.abspath(script)

globals_["_js_node_program"] = lambda: True
globals_["_js_os"] = types.SimpleNamespace(path=types.SimpleNamespace(abspath=abspath))
answers, errors = [], []

def call():
    try:
        answers.append(rt._js_node_argv())
    except BaseException as error:
        errors.append(error)

threads = [threading.Thread(target=call) for _ in range(4)]
try:
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join(10)
finally:
    globals_["_js_node_program"], globals_["_js_os"] = original_program, original_os
assert all(not thread.is_alive() for thread in threads), "argv builders did not finish"
assert not errors, errors
assert len(answers) == 4
assert all(answer is answers[0] for answer in answers)
assert answers[0] == expected, answers[0]
print("process argv: complete, same identity")
